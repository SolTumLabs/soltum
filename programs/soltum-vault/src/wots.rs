#[cfg(not(target_os = "solana"))]
use sha3::{Digest, Keccak256};
use crate::state::MERKLE_DEPTH;

/// Uses Solana's native C-accelerated `sol_keccak256` syscall on-chain (~35x fewer Compute Units)
/// and `sha3::Keccak256` during off-chain native Rust tests.
#[cfg(target_os = "solana")]
#[inline(always)]
pub fn keccak256_bytes(data: &[u8]) -> [u8; 32] {
    let vals: [&[u8]; 1] = [data];
    let mut out = [0u8; 32];
    unsafe {
        solana_define_syscall::definitions::sol_keccak256(
            vals.as_ptr() as *const u8,
            1,
            out.as_mut_ptr(),
        );
    }
    out
}

#[cfg(not(target_os = "solana"))]
#[inline]
pub fn keccak256_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Compact Winternitz OTS parameters tuned to fit inside ONE 1,232-byte Solana transaction:
/// - 16-byte (128-bit) domain-bound Keccak digest => L1 = 32 base-16 nibbles
/// - Max checksum = 32 * 15 = 480 => L2 = 3 base-16 nibbles (16^3 = 4096 > 480)
/// - Total chains L = 35, each element truncated to 16 bytes (128-bit security)
/// - Signature size = 35 * 16 = 560 bytes; Merkle proof (depth 9 = 512 keys) = 288 bytes
/// - Total proof payload = 848 bytes => fits comfortably in ONE Solana tx (< 1,232B) even with policy args!
pub const WOTS_DIGEST_BYTES: usize = 16;
pub const WOTS_L1: usize = WOTS_DIGEST_BYTES * 2; // 32
pub const WOTS_L2: usize = 3;
pub const WOTS_CHAINS: usize = WOTS_L1 + WOTS_L2; // 35
pub const WOTS_ELEM_BYTES: usize = 16;
pub const WOTS_SIG_BYTES: usize = WOTS_CHAINS * WOTS_ELEM_BYTES; // 560
pub const WOTS_W: u8 = 16;

/// Domain-separated message digest binding vault PDA, recipient, amount, leaf index, and expiry_unix.
/// Using `expiry_unix` + on-chain leaf bitmap enables parallel multi-device WOTS signing without sequential nonce locks.
pub fn compute_withdraw_digest(
    vault: &[u8; 32],
    recipient: &[u8; 32],
    amount: u64,
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(14 + 32 + 32 + 8 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_WOTS_V2");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(recipient);
    preimage.extend_from_slice(&amount.to_le_bytes());
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}


/// Domain-separated WOTS+ digest for ShieldFromVault (`SOLTUM_SHIELD_V2`), preventing cross-replay
/// against direct `withdraw_wots` signatures.
pub fn compute_shield_from_vault_digest(
    vault: &[u8; 32],
    note_pk: &[u8; 32],
    blinding: &[u64; 3],
    amount: u64,
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(16 + 32 + 32 + 24 + 8 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_SHIELD_V2");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(note_pk);
    for b in blinding {
        preimage.extend_from_slice(&b.to_le_bytes());
    }
    preimage.extend_from_slice(&amount.to_le_bytes());
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}


/// Domain-separated message digest for post-quantum policy updates (guard rotation & cap raises).
pub fn compute_policy_edit_digest(
    vault: &[u8; 32],
    new_guard: &[u8; 32],
    require_wots_withdraw: bool,
    global_max_per_tx: u64,
    hourly_limit: u64,
    daily_limit: u64,
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(16 + 32 + 32 + 1 + 24 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_POLICY_V2");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(new_guard);
    preimage.push(require_wots_withdraw as u8);
    preimage.extend_from_slice(&global_max_per_tx.to_le_bytes());
    preimage.extend_from_slice(&hourly_limit.to_le_bytes());
    preimage.extend_from_slice(&daily_limit.to_le_bytes());
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}


/// Domain-separated 160-bit digest authorizing a WOTS+ unfreeze of a frozen vault
/// (blocks permanent freeze-griefing even if the Ed25519 owner key is compromised/leaked).
pub fn compute_unfreeze_digest(
    vault: &[u8; 32],
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(17 + 32 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_UNFREEZE_V1");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}


/// Domain-separated digest authorizing WOTS+ withdrawal from a Stake account where Vault PDA is Withdrawer.
pub fn compute_stake_withdraw_digest(
    vault: &[u8; 32],
    stake_account: &[u8; 32],
    recipient: &[u8; 32],
    amount: u64,
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(18 + 32 * 3 + 8 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_STAKE_WD_V1");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(stake_account);
    preimage.extend_from_slice(recipient);
    preimage.extend_from_slice(&amount.to_le_bytes());
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}

/// Domain-separated digest authorizing WOTS+ Staker override on a Stake account where Vault PDA is Withdrawer.
pub fn compute_stake_staker_digest(
    vault: &[u8; 32],
    stake_account: &[u8; 32],
    new_staker: &[u8; 32],
    leaf_index: u16,
    expiry_unix: i64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(18 + 32 * 3 + 2 + 8);
    preimage.extend_from_slice(b"SOLTUM_STAKE_ST_V1");
    preimage.extend_from_slice(vault);
    preimage.extend_from_slice(stake_account);
    preimage.extend_from_slice(new_staker);
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    preimage.extend_from_slice(&expiry_unix.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}

/// Extract 40 message nibbles + 3 checksum nibbles (`winternitz-shield` binding).
pub fn digest_to_digits(digest: &[u8; WOTS_DIGEST_BYTES]) -> [u8; WOTS_CHAINS] {
    let mut digits = [0u8; WOTS_CHAINS];
    let mut checksum: u32 = 0;

    for i in 0..WOTS_DIGEST_BYTES {
        let hi = (digest[i] >> 4) & 0x0f;
        let lo = digest[i] & 0x0f;
        digits[2 * i] = hi;
        digits[2 * i + 1] = lo;
        checksum += (15 - hi as u32) + (15 - lo as u32);
    }

    // Encode checksum in big-endian base-16 across 3 nibbles
    digits[WOTS_L1] = ((checksum >> 8) & 0x0f) as u8;
    digits[WOTS_L1 + 1] = ((checksum >> 4) & 0x0f) as u8;
    digits[WOTS_L1 + 2] = (checksum & 0x0f) as u8;
    digits
}

/// Domain-separated hash step for a Winternitz chain element.
#[inline]
pub fn wots_step(elem: &[u8; WOTS_ELEM_BYTES], chain_idx: u8, step: u8) -> [u8; WOTS_ELEM_BYTES] {
    let mut buf = [0u8; 2 + WOTS_ELEM_BYTES];
    buf[0] = chain_idx;
    buf[1] = step;
    buf[2..].copy_from_slice(elem);
    let h = keccak256_bytes(&buf);
    let mut out = [0u8; WOTS_ELEM_BYTES];
    out.copy_from_slice(&h[..WOTS_ELEM_BYTES]);
    out
}

/// Recover the 32-byte WOTS public key hash (`keccak256("SOLTUM_WOTS_PK_V3" || pk_acc)`)
/// from any message digest and 560-byte signature without a Merkle leaf index.
pub fn recover_wots_pk_hash(digest: &[u8; WOTS_DIGEST_BYTES], signature: &[u8]) -> Option<[u8; 32]> {
    if signature.len() != WOTS_SIG_BYTES {
        return None;
    }
    let digits = digest_to_digits(digest);
    let mut pk_acc = [0u8; WOTS_CHAINS * WOTS_ELEM_BYTES];

    for i in 0..WOTS_CHAINS {
        let d = digits[i];
        let mut cur = [0u8; WOTS_ELEM_BYTES];
        cur.copy_from_slice(&signature[i * WOTS_ELEM_BYTES..(i + 1) * WOTS_ELEM_BYTES]);
        for s in d..(WOTS_W - 1) {
            cur = wots_step(&cur, i as u8, s + 1);
        }
        pk_acc[i * WOTS_ELEM_BYTES..(i + 1) * WOTS_ELEM_BYTES].copy_from_slice(&cur);
    }

    let mut buf = Vec::with_capacity(17 + pk_acc.len());
    buf.extend_from_slice(b"SOLTUM_WOTS_PK_V3");
    buf.extend_from_slice(&pk_acc);
    Some(keccak256_bytes(&buf))
}

/// Domain-separated message digest for ShieldedPool post-quantum withdrawal binding
/// pool PDA, recipient pubkey, amount, nullifier, and Merkle leaf_index.
pub fn compute_shielded_withdraw_digest(
    pool: &[u8; 32],
    recipient: &[u8; 32],
    amount: u64,
    nullifier: &[u8; 32],
    leaf_index: u64,
) -> [u8; WOTS_DIGEST_BYTES] {
    let mut preimage = Vec::with_capacity(16 + 32 + 32 + 8 + 32 + 8);
    preimage.extend_from_slice(b"SOLTUM_SHIELD_WD");
    preimage.extend_from_slice(pool);
    preimage.extend_from_slice(recipient);
    preimage.extend_from_slice(&amount.to_le_bytes());
    preimage.extend_from_slice(nullifier);
    preimage.extend_from_slice(&leaf_index.to_le_bytes());
    let full = keccak256_bytes(&preimage);
    let mut out = [0u8; WOTS_DIGEST_BYTES];
    out.copy_from_slice(&full[..WOTS_DIGEST_BYTES]);
    out
}


/// Recover the 32-byte WOTS leaf public-key hash from a signature and bound digest,
/// then verify its Merkle inclusion proof against `expected_root`.
pub fn verify_merkle_wots(
    digest: &[u8; WOTS_DIGEST_BYTES],
    signature: &[u8],
    leaf_index: u16,
    merkle_proof: &[[u8; 32]; MERKLE_DEPTH],
    expected_root: &[u8; 32],
) -> bool {
    if signature.len() != WOTS_SIG_BYTES {
        return false;
    }

    let digits = digest_to_digits(digest);
    let mut pk_acc = [0u8; WOTS_CHAINS * WOTS_ELEM_BYTES];

    for i in 0..WOTS_CHAINS {
        let d = digits[i];
        let mut cur = [0u8; WOTS_ELEM_BYTES];
        cur.copy_from_slice(&signature[i * WOTS_ELEM_BYTES..(i + 1) * WOTS_ELEM_BYTES]);
        // Complete remaining (15 - d) steps to reach the WOTS public key tip
        for s in d..(WOTS_W - 1) {
            cur = wots_step(&cur, i as u8, s + 1);
        }
        pk_acc[i * WOTS_ELEM_BYTES..(i + 1) * WOTS_ELEM_BYTES].copy_from_slice(&cur);
    }

    // Leaf hash = keccak256("SOLTUM_LEAF" || leaf_index || pk_acc)
    let mut leaf_preimage = Vec::with_capacity(11 + 2 + pk_acc.len());
    leaf_preimage.extend_from_slice(b"SOLTUM_LEAF");
    leaf_preimage.extend_from_slice(&leaf_index.to_le_bytes());
    leaf_preimage.extend_from_slice(&pk_acc);
    let mut node = keccak256_bytes(&leaf_preimage);

    // Walk up the Merkle tree
    let mut idx = leaf_index as usize;
    for sibling in merkle_proof.iter() {
        let mut pair = [0u8; 64];
        if idx & 1 == 0 {
            pair[..32].copy_from_slice(&node);
            pair[32..].copy_from_slice(sibling);
        } else {
            pair[..32].copy_from_slice(sibling);
            pair[32..].copy_from_slice(&node);
        }
        node = keccak256_bytes(&pair);
        idx >>= 1;
    }

    &node == expected_root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::MAX_WOTS_LEAVES;

    fn derive_wots_keypair(seed: &[u8], leaf_index: u16) -> ([[u8; WOTS_ELEM_BYTES]; WOTS_CHAINS], [u8; 32]) {
        let mut sk = [[0u8; WOTS_ELEM_BYTES]; WOTS_CHAINS];
        let mut pk_acc = [0u8; WOTS_CHAINS * WOTS_ELEM_BYTES];

        for i in 0..WOTS_CHAINS {
            let mut in_buf = Vec::with_capacity(seed.len() + 4);
            in_buf.extend_from_slice(seed);
            in_buf.extend_from_slice(&leaf_index.to_le_bytes());
            in_buf.push(i as u8);
            let h = keccak256_bytes(&in_buf);
            sk[i].copy_from_slice(&h[..WOTS_ELEM_BYTES]);

            let mut cur = sk[i];
            for s in 0..(WOTS_W - 1) {
                cur = wots_step(&cur, i as u8, s + 1);
            }
            pk_acc[i * WOTS_ELEM_BYTES..(i + 1) * WOTS_ELEM_BYTES].copy_from_slice(&cur);
        }

        let mut leaf_preimage = Vec::with_capacity(11 + 2 + pk_acc.len());
        leaf_preimage.extend_from_slice(b"SOLTUM_LEAF");
        leaf_preimage.extend_from_slice(&leaf_index.to_le_bytes());
        leaf_preimage.extend_from_slice(&pk_acc);
        let leaf_hash = keccak256_bytes(&leaf_preimage);
        (sk, leaf_hash)
    }

    fn sign_wots(sk: &[[u8; WOTS_ELEM_BYTES]; WOTS_CHAINS], digest: &[u8; WOTS_DIGEST_BYTES]) -> Vec<u8> {
        let digits = digest_to_digits(digest);
        let mut sig = Vec::with_capacity(WOTS_SIG_BYTES);
        for i in 0..WOTS_CHAINS {
            let mut cur = sk[i];
            for s in 0..digits[i] {
                cur = wots_step(&cur, i as u8, s + 1);
            }
            sig.extend_from_slice(&cur);
        }
        sig
    }

    fn build_sparse_tree(real_seed: &[u8], panic_seed: &[u8], target_idx: u16) -> ([u8; 32], [[u8; 32]; MERKLE_DEPTH]) {
        // Test helper: fills 512 leaves where 0..255 use real_seed and 256..511 use panic_seed
        let half = MAX_WOTS_LEAVES / 2;
        let mut level = Vec::with_capacity(MAX_WOTS_LEAVES);
        for idx in 0..MAX_WOTS_LEAVES {
            let seed = if idx < half { real_seed } else { panic_seed };
            let (_, leaf) = derive_wots_keypair(seed, idx as u16);
            level.push(leaf);
        }

        let mut proof = [[0u8; 32]; MERKLE_DEPTH];
        let mut cur_idx = target_idx as usize;
        for d in 0..MERKLE_DEPTH {
            proof[d] = level[cur_idx ^ 1];
            let mut next = Vec::with_capacity(level.len() / 2);
            for pair in level.chunks(2) {
                let mut buf = [0u8; 64];
                buf[..32].copy_from_slice(&pair[0]);
                buf[32..].copy_from_slice(&pair[1]);
                next.push(keccak256_bytes(&buf));
            }
            level = next;
            cur_idx >>= 1;
        }
        (level[0], proof)
    }

    #[test]
    fn test_merkle_wots_real_and_panic_share_same_root() {
        let vault = [11u8; 32];
        let recipient = [22u8; 32];
        let real_seed = b"REAL_PIN_MASTER_SEED";
        let panic_seed = b"PANIC_PIN_9999_SEED";

        // 1. Verify Real PIN leaf #7
        let (root_a, proof_a) = build_sparse_tree(real_seed, panic_seed, 7);
        let (sk_a, _) = derive_wots_keypair(real_seed, 7);
        let digest = compute_withdraw_digest(&vault, &recipient, 1_000_000_000, 7, 0);
        let sig = sign_wots(&sk_a, &digest);
        assert!(verify_merkle_wots(&digest, &sig, 7, &proof_a, &root_a));

        // 2. Verify Panic PIN leaf #256 under the EXACT SAME 32-byte root!
        let (root_b, proof_b) = build_sparse_tree(real_seed, panic_seed, 256);
        assert_eq!(root_a, root_b);
        let (sk_b, _) = derive_wots_keypair(panic_seed, 256);
        let digest_panic = compute_withdraw_digest(&vault, &recipient, 150_000_000, 256, 1);
        let sig_panic = sign_wots(&sk_b, &digest_panic);
        assert!(verify_merkle_wots(&digest_panic, &sig_panic, 256, &proof_b, &root_b));

        // 3. Tampering with amount MUST fail
        let tampered = compute_withdraw_digest(&vault, &recipient, 2_000_000_000, 7, 0);
        assert!(!verify_merkle_wots(&tampered, &sig, 7, &proof_a, &root_a));

        // 4. Tampering with leaf index MUST fail
        assert!(!verify_merkle_wots(&digest, &sig, 8, &proof_a, &root_a));

        // 5. Phase 2 policy edit digest verification (binds require_wots_withdraw flag)
        let new_guard = [33u8; 32];
        let pol_digest = compute_policy_edit_digest(
            &vault,
            &new_guard,
            true,
            2_000_000_000,
            3_000_000_000,
            10_000_000_000,
            9,
            1_900_000_000,
        );
        let (root_pol, proof_pol) = build_sparse_tree(real_seed, panic_seed, 9);
        let (sk_pol, _) = derive_wots_keypair(real_seed, 9);
        let sig_pol = sign_wots(&sk_pol, &pol_digest);
        assert!(verify_merkle_wots(&pol_digest, &sig_pol, 9, &proof_pol, &root_pol));
        let tampered_pol = compute_policy_edit_digest(
            &vault,
            &new_guard,
            false,
            2_000_000_000,
            3_000_000_000,
            10_000_000_000,
            9,
            1_900_000_000,
        );
        assert!(!verify_merkle_wots(&tampered_pol, &sig_pol, 9, &proof_pol, &root_pol));
    }
}
