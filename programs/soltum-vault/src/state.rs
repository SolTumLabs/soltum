use anchor_lang::prelude::*;
use crate::error::SolTumError;
use crate::wots::keccak256_bytes;

pub const MERKLE_DEPTH: usize = 9;
pub const MAX_WOTS_LEAVES: usize = 1 << MERKLE_DEPTH; // 512
pub const BITMAP_WORDS: usize = MAX_WOTS_LEAVES / 64; // 8 u64 words = 64 bytes
pub const RECOVERY_TIMELOCK_SECS: i64 = 7 * 24 * 3600; // 604,800s

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RateWindow {
    pub hourly_limit: u64,
    pub daily_limit: u64,
    pub hourly_spent: u64,
    pub daily_spent: u64,
    pub hourly_window_start: i64,
    pub daily_window_start: i64,
}

impl RateWindow {
    pub fn check_and_record(&mut self, amount: u64, now: i64) -> Result<()> {
        if now.saturating_sub(self.hourly_window_start) >= 3600 {
            self.hourly_window_start = now;
            self.hourly_spent = 0;
        }
        if now.saturating_sub(self.daily_window_start) >= 86_400 {
            self.daily_window_start = now;
            self.daily_spent = 0;
        }

        if self.hourly_limit > 0 {
            let next_hour = self
                .hourly_spent
                .checked_add(amount)
                .ok_or(SolTumError::MathOverflow)?;
            require!(next_hour <= self.hourly_limit, SolTumError::ExceedsHourlyLimit);
            self.hourly_spent = next_hour;
        }

        if self.daily_limit > 0 {
            let next_day = self
                .daily_spent
                .checked_add(amount)
                .ok_or(SolTumError::MathOverflow)?;
            require!(next_day <= self.daily_limit, SolTumError::ExceedsDailyLimit);
            self.daily_spent = next_day;
        }

        Ok(())
    }
}

#[account]
pub struct SolTumVault {
    /// Immutable PDA seed (set to initial owner at init) so `owner` can rotate cleanly on recovery.
    pub vault_seed: Pubkey,
    /// Mutable controller of the vault.
    pub owner: Pubkey,
    pub guard_cosigner: Pubkey,
    pub wots_merkle_root: [u8; 32],
    pub is_frozen: bool,
    pub require_wots_withdraw: bool,
    pub require_wots_for_policy_edits: bool,
    pub global_max_per_tx: u64,
    pub limits: RateWindow,
    pub consumed_leaves: [u64; BITMAP_WORDS],
    pub recovery_key: Pubkey,
    pub recovery_unlock_at: i64,
    pub last_heartbeat_at: i64,
    pub inactivity_timeout_secs: i64,
    /// Incrementing `session_epoch` instantaneously revokes ALL existing AppSessions in 1 tx.
    pub session_epoch: u64,
    /// Atomic Flash-Swap Bracket state (`begin_session_swap` -> DEX -> `finalize_session_swap`).
    pub swap_in_progress: bool,
    pub swap_out_lamports: u64,
    pub swap_expected_min_return: u64,
    pub swap_pre_lamports: u64,
    pub vault_name: [u8; 32],
    pub bump: u8,
}

impl SolTumVault {
    pub const LEN: usize = 8   // discriminator
        + 32  // vault_seed
        + 32  // owner
        + 32  // guard_cosigner
        + 32  // wots_merkle_root
        + 1   // is_frozen
        + 1   // require_wots_withdraw
        + 1   // require_wots_for_policy_edits
        + 8   // global_max_per_tx
        + 48  // RateWindow
        + (8 * BITMAP_WORDS) // 128 bytes consumed_leaves
        + 32  // recovery_key
        + 8   // recovery_unlock_at
        + 8   // last_heartbeat_at
        + 8   // inactivity_timeout_secs
        + 8   // session_epoch
        + 1   // swap_in_progress
        + 8   // swap_out_lamports
        + 8   // swap_expected_min_return
        + 8   // swap_pre_lamports
        + 32  // vault_name
        + 1;  // bump

    pub fn is_leaf_consumed(&self, index: u16) -> bool {
        let idx = index as usize;
        let word = idx / 64;
        let bit = idx % 64;
        (self.consumed_leaves[word] & (1u64 << bit)) != 0
    }

    pub fn mark_leaf_consumed(&mut self, index: u16) -> Result<()> {
        let idx = index as usize;
        require!(idx < MAX_WOTS_LEAVES, SolTumError::WotsIndexOutOfBounds);
        require!(!self.is_leaf_consumed(index), SolTumError::WotsLeafAlreadyConsumed);
        let word = idx / 64;
        let bit = idx % 64;
        self.consumed_leaves[word] |= 1u64 << bit;
        Ok(())
    }

    pub fn compute_recovery_unlock(&self, now: i64) -> i64 {
        if self.inactivity_timeout_secs > 0
            && now.saturating_sub(self.last_heartbeat_at) >= self.inactivity_timeout_secs
        {
            now
        } else {
            now.saturating_add(RECOVERY_TIMELOCK_SECS)
        }
    }
}

#[account]
pub struct AppSession {
    pub vault: Pubkey,
    pub session_pubkey: Pubkey,
    pub app_label: [u8; 24],
    pub session_epoch: u64,
    pub is_active: bool,
    pub is_paused: bool,
    pub swap_only: bool,
    pub max_per_tx: u64,
    pub limits: RateWindow,
    pub expires_at: i64,
    pub allowed_program: Pubkey,
    pub tee_delegated: bool,
    pub tee_enclave_pubkey: Pubkey,
    pub bump: u8,
}

impl AppSession {
    pub const LEN: usize = 8 + 32 + 32 + 24 + 8 + 1 + 1 + 1 + 8 + 48 + 8 + 32 + 1 + 32 + 1;
}

#[account]
pub struct VaultNameRecord {
    pub vault: Pubkey,
    pub owner: Pubkey,
    pub name: [u8; 32],
    pub bump: u8,
}

impl VaultNameRecord {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 1;
}

/// Validates and packs a canonical `.soltum` handle (3..=24 chars `[a-z0-9_-]`,
/// alphanumeric start/end, zero whitespace/uppercase/unicode homoglyphs).
pub fn normalize_soltum_name(raw: &[u8]) -> Result<[u8; 32]> {
    require!(raw.len() >= 3 && raw.len() <= 24, SolTumError::InvalidVaultName);
    let is_alnum = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    require!(is_alnum(raw[0]) && is_alnum(raw[raw.len() - 1]), SolTumError::InvalidVaultName);
    for &b in raw {
        require!(is_alnum(b) || b == b'-' || b == b'_', SolTumError::InvalidVaultName);
    }
    let mut out = [0u8; 32];
    out[..raw.len()].copy_from_slice(raw);
    Ok(out)
}

#[account]
pub struct CashNote {
    pub claim_pubkey: Pubkey,
    pub amount: u64,
    pub created_at: i64,
    pub bump: u8,
}

impl CashNote {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 1;
}

#[account]
pub struct ConfidentialAnchor {
    pub vault: Pubkey,
    pub shielded_commitment: [u8; 32],
    pub cow_batch_root: [u8; 32],
    pub batch_seq: u64,
    pub updated_at: i64,
    pub bump: u8,
}

impl ConfidentialAnchor {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 8 + 1;
}

pub const ROOT_HISTORY_SIZE: usize = 32;

/// Permissionless Post-Quantum Shielded Pool PDA (ownerless at L1 — zero admin keys).
/// Owns an on-chain Depth-20 Incremental Poseidon2 Merkle Tree + 32-root circular history.
#[account]
pub struct ShieldedPool {
    pub epoch_id: u64,
    pub state_root: [u8; 32],
    pub prev_epoch_root: [u8; 32],
    pub innocence_root: [u8; 32],
    pub commitment_count: u64,
    pub total_shielded_lamports: u64,
    pub root_history_idx: u8,
    pub frontier: [[u8; 32]; crate::pq_stark::TREE_DEPTH],
    pub root_history: [[u8; 32]; ROOT_HISTORY_SIZE],
    pub bump: u8,
    /// Pending output commitments from an anchored epoch batch waiting to be flushed 1-by-1 (< 1M CU each).
    pub pending_outputs: [[u8; 32]; crate::pq_stark::MAX_BATCH_OUTPUTS],
    pub pending_output_count: u8,
}

impl ShieldedPool {
    pub const LEN: usize = 8
        + 8
        + 32
        + 32
        + 32
        + 8
        + 8
        + 1
        + (32 * crate::pq_stark::TREE_DEPTH)
        + (32 * ROOT_HISTORY_SIZE)
        + 1
        + (32 * crate::pq_stark::MAX_BATCH_OUTPUTS)
        + 1;

    pub fn has_root(&self, root: &[u8; 32]) -> bool {
        if *root == [0u8; 32] {
            return false;
        }
        self.state_root == *root || self.root_history.iter().any(|r| r == root)
    }

    pub fn append_commitment(&mut self, commitment: &[u8; 32]) -> Result<[u8; 32]> {
        require!(
            self.commitment_count < (1u64 << crate::pq_stark::TREE_DEPTH),
            SolTumError::MathOverflow
        );
        let zeros = &crate::pq_stark::POSEIDON2_ZERO_HASHES;
        let mut cur = *commitment;
        let mut cur_felts = crate::pq_stark::bytes32_to_felts(&cur);
        let mut n = self.commitment_count;
        for d in 0..crate::pq_stark::TREE_DEPTH {
            let zero_f = crate::pq_stark::bytes32_to_felts(&zeros[d]);
            if (n & 1) == 0 {
                self.frontier[d] = cur;
                cur_felts = crate::pq_stark::poseidon2_compress(
                    crate::pq_stark::DOMAIN_MERKLE,
                    &cur_felts,
                    &zero_f,
                );
            } else {
                let left_f = crate::pq_stark::bytes32_to_felts(&self.frontier[d]);
                cur_felts = crate::pq_stark::poseidon2_compress(
                    crate::pq_stark::DOMAIN_MERKLE,
                    &left_f,
                    &cur_felts,
                );
            }
            if d + 1 < crate::pq_stark::TREE_DEPTH && ((n >> 1) & 1) == 0 {
                cur = crate::pq_stark::felts_to_bytes32(&cur_felts);
            }
            n >>= 1;
        }
        cur = crate::pq_stark::felts_to_bytes32(&cur_felts);
        self.commitment_count = self
            .commitment_count
            .checked_add(1)
            .ok_or(SolTumError::MathOverflow)?;
        self.state_root = cur;
        let next_idx = ((self.root_history_idx as usize) + 1) % ROOT_HISTORY_SIZE;
        self.root_history[next_idx] = cur;
        self.root_history_idx = next_idx as u8;
        Ok(cur)
    }
}

/// Permissionless multi-tx proof streaming & staged verification buffer for FRI-STARK proofs.
/// Layout:
/// [0..8]   TAG ("STARKBUF")
/// [8..40]  authority (Pubkey)
/// [40..44] total_len (u32)
/// [44..48] written_len (u32)
/// [48]     bump (u8)
/// [49]     stage (u8: 0=uploading, 1=Withdraw OOD locked, 2=Batch OOD locked)
/// [50..82] pub_in_hash ([u8; 32])
/// [82..114] ts_after_z ([u8; 32])
/// [114..130] z_bytes ([u8; 16])
/// [130..138] queries_mask (u64 LE bitmask of verified FRI queries)
pub struct StarkProofBufferHeader {
    pub authority: Pubkey,
    pub total_len: u32,
    pub written_len: u32,
    pub bump: u8,
}

impl StarkProofBufferHeader {
    pub const LEN: usize = 8 + 32 + 4 + 4 + 1 + 1 + 32 + 32 + 16 + 8; // 138B
    pub const TAG: [u8; 8] = *b"STARKBUF";
}

/// 1-Time Nullifier PDA (`seeds = [b"soltum_nullifier", nullifier]`) preventing any double-spend.
#[account]
pub struct NullifierRecord {
    pub nullifier: [u8; 32],
    pub spent_epoch: u64,
    pub bump: u8,
}

impl NullifierRecord {
    pub const LEN: usize = 8 + 32 + 8 + 1;
}

pub fn compute_shielded_step(prev_root: &[u8; 32], commitment: &[u8; 32], index: u64) -> [u8; 32] {
    let mut buf = Vec::with_capacity(16 + 32 + 32 + 8);
    buf.extend_from_slice(b"SOLTUM_SHIELD_V3");
    buf.extend_from_slice(prev_root);
    buf.extend_from_slice(commitment);
    buf.extend_from_slice(&index.to_le_bytes());
    keccak256_bytes(&buf)
}

pub fn compute_shielded_utxo_commitment(
    wots_pk_hash: &[u8; 32],
    amount_lamports: u64,
    blinding: &[u8; 32],
) -> [u8; 32] {
    let mut buf = Vec::with_capacity(14 + 32 + 8 + 32);
    buf.extend_from_slice(b"SOLTUM_UTXO_V3");
    buf.extend_from_slice(wots_pk_hash);
    buf.extend_from_slice(&amount_lamports.to_le_bytes());
    buf.extend_from_slice(blinding);
    keccak256_bytes(&buf)
}

pub fn compute_shielded_nullifier(
    wots_pk_hash: &[u8; 32],
    commitment: &[u8; 32],
    leaf_index: u64,
) -> [u8; 32] {
    let mut buf = Vec::with_capacity(14 + 32 + 32 + 8);
    buf.extend_from_slice(b"SOLTUM_NULL_V3");
    buf.extend_from_slice(wots_pk_hash);
    buf.extend_from_slice(commitment);
    buf.extend_from_slice(&leaf_index.to_le_bytes());
    keccak256_bytes(&buf)
}

pub fn verify_keccak_merkle_branch(
    root: &[u8; 32],
    leaf: &[u8; 32],
    branch: &[[u8; 32]],
    leaf_index: u64,
) -> bool {
    if branch.len() > 32 {
        return false;
    }
    let mut node = *leaf;
    let mut idx = leaf_index;
    for sibling in branch.iter() {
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
    &node == root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_window_enforces_hourly_and_daily_caps() {
        let mut rw = RateWindow {
            hourly_limit: 500,
            daily_limit: 1_000,
            hourly_spent: 0,
            daily_spent: 0,
            hourly_window_start: 10_000,
            daily_window_start: 10_000,
        };
        assert!(rw.check_and_record(300, 10_100).is_ok());
        assert!(rw.check_and_record(250, 10_200).is_err());
        assert!(rw.check_and_record(200, 10_200).is_ok());
        assert!(rw.check_and_record(500, 13_600).is_ok());
        assert!(rw.check_and_record(1, 13_650).is_err());
        assert!(rw.check_and_record(400, 96_400).is_ok());
    }

    #[test]
    fn test_consumed_leaf_bitmap_blocks_reuse_and_epoch_recovery() {
        let mut vault = SolTumVault {
            vault_seed: Pubkey::default(),
            owner: Pubkey::default(),
            guard_cosigner: Pubkey::default(),
            wots_merkle_root: [0u8; 32],
            is_frozen: false,
            require_wots_withdraw: true,
            require_wots_for_policy_edits: false,
            global_max_per_tx: 0,
            limits: RateWindow::default(),
            consumed_leaves: [0u64; BITMAP_WORDS],
            recovery_key: Pubkey::default(),
            recovery_unlock_at: 0,
            last_heartbeat_at: 1_000,
            inactivity_timeout_secs: 86_400 * 180,
            session_epoch: 1,
            swap_in_progress: false,
            swap_out_lamports: 0,
            swap_expected_min_return: 0,
            swap_pre_lamports: 0,
            vault_name: [0u8; 32],
            bump: 255,
        };
        assert!(vault.mark_leaf_consumed(256).is_ok());
        assert!(vault.is_leaf_consumed(256));
        assert!(vault.mark_leaf_consumed(256).is_err());
        assert!(vault.mark_leaf_consumed(MAX_WOTS_LEAVES as u16).is_err());

        assert_eq!(vault.compute_recovery_unlock(5_000), 5_000 + RECOVERY_TIMELOCK_SECS);
        let after_180d = 1_000 + 86_400 * 180;
        assert_eq!(vault.compute_recovery_unlock(after_180d), after_180d);
    }
}
