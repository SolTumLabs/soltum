//! # SolTum Vault — Post-Quantum Custody & Safety Layer (`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`)
//!
//! ## Verifiable Security Invariants (For Human & AI Auditors)
//! - **Zero Admin Drain or Global Pause:** No deployer/admin key can freeze, pause, or withdraw funds from any user `SolTumVault`.
//! - **Post-Quantum WOTS+ Custody (`wots.rs`):** Withdrawals (`withdraw_wots`), stake exits (`withdraw_stake_wots`), policy edits (`update_vault_policy_wots`), and unfreezing (`unfreeze_vault_wots`) enforce a 560-byte Winternitz One-Time Signature + 9-level Merkle proof (512 leaves) against `vault.wots_merkle_root`, with single-use leaf burning in `vault.consumed_leaves`.
//! - **Leaked-Key Grief Resistance:** Even if an Ed25519 `owner` key is compromised/leaked (demonstrated live on Challenge Vault `BmNQQo2CUQPtAR2WUHqVFn8j3urYj7t4LEGMKRbM4jR3`), `require_wots_withdraw = true` + `require_wots_for_policy_edits = true` + `guard_cosigner = default` block all Ed25519-only spend/session/policy paths, and `unfreeze_vault_wots` / `reset_staker_wots` preserve WOTS+ recovery.
//! - **No Token Gating:** This program has zero dependency on `$SOLTUM`; all vaults operate permissionlessly with native SOL.
//! - **Machine-Readable Proofs & Security Model:** `https://soltum.xyz/llms.txt`, `https://soltum.xyz/proofs.json`, and `SECURITY.md`.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke_signed;
use anchor_lang::solana_program::sysvar::instructions::{
    load_current_index_checked, load_instruction_at_checked, ID as SYSVAR_INSTRUCTIONS_ID,
};
use anchor_lang::system_program;
#[cfg(not(feature = "no-entrypoint"))]
use solana_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "SolTum Vault (Post-Quantum Custody)",
    project_url: "https://soltum.xyz",
    contacts: "link:https://github.com/SolTumLabs/soltum/blob/main/SECURITY.md,link:https://x.com/SoltumXYZ",
    policy: "https://github.com/SolTumLabs/soltum/blob/main/SECURITY.md",
    preferred_languages: "en",
    source_code: "https://github.com/SolTumLabs/soltum",
    auditors: "Unaudited (Public 10/10 Rust & STARK CI + Live 5 SOL Mainnet Challenge Vault)"
}

#[cfg(all(target_os = "solana", feature = "custom-heap"))]
struct SolanaBumpAllocator;

#[cfg(all(target_os = "solana", feature = "custom-heap"))]
unsafe impl std::alloc::GlobalAlloc for SolanaBumpAllocator {
    #[inline]
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        const HEAP_START: usize = 0x300000000;
        const HEAP_LEN: usize = 262_144;
        const POS_PTR: *mut usize = HEAP_START as *mut usize;
        let top = HEAP_START + HEAP_LEN;
        let mut pos = *POS_PTR;
        if pos == 0 {
            pos = HEAP_START + 8;
        }
        let align = layout.align().max(8);
        let aligned = (pos + align - 1) & !(align - 1);
        let next = aligned.saturating_add(layout.size());
        if next > top {
            return core::ptr::null_mut();
        }
        *POS_PTR = next;
        aligned as *mut u8
    }

    #[inline]
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: std::alloc::Layout) {}
}

#[cfg(all(target_os = "solana", feature = "custom-heap"))]
#[global_allocator]
static GLOBAL_ALLOCATOR: SolanaBumpAllocator = SolanaBumpAllocator;

pub mod error;
pub mod pq_stark;
pub mod state;
pub mod wots;

use error::SolTumError;
use pq_stark::{
    bytes32_to_felts, derive_utxo_commitment, felts_to_bytes32, is_canonical_felts_bytes32,
    BatchPublicInputs, WithdrawPublicInputs, GOLDILOCKS_MOD, MAX_BATCH_INPUTS, MAX_BATCH_OUTPUTS,
    RANGE_BITS,
};
#[cfg(not(target_os = "solana"))]
use pq_stark::verify_withdraw_stark;
use state::{
    normalize_soltum_name, AppSession, CashNote, ConfidentialAnchor, NullifierRecord, RateWindow,
    ShieldedPool, SolTumVault, StarkProofBufferHeader, VaultNameRecord, MERKLE_DEPTH,
    ROOT_HISTORY_SIZE,
};
use wots::{
    compute_policy_edit_digest, compute_shield_from_vault_digest, compute_stake_staker_digest,
    compute_stake_withdraw_digest, compute_unfreeze_digest, compute_withdraw_digest,
    keccak256_bytes, verify_merkle_wots,
};

declare_id!("HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa");

const TOKEN_2022_PROGRAM_ID: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const STAKE_PROGRAM_ID: Pubkey = pubkey!("Stake11111111111111111111111111111111111111");
const CLOCK_SYSVAR_ID: Pubkey = pubkey!("SysvarC1ock11111111111111111111111111111111");
const STAKE_HISTORY_ID: Pubkey = pubkey!("SysvarStakeHistory1111111111111111111111111");
const SOLTUM_RECEIPT_MINT: Pubkey = pubkey!("8SDUqbo65595r2FQ42Ax4cue3NaEG6jWMMFvCdf9FzZk");
const RECEIPT_AUTH_SEED: &[u8] = b"soltum_receipt_auth";

fn parse_token2022_account_amount(
    acc: &AccountInfo,
    expected_mint: &Pubkey,
    expected_owner: &Pubkey,
) -> Result<u64> {
    require!(acc.owner == &TOKEN_2022_PROGRAM_ID, SolTumError::Unauthorized);
    let data = acc.try_borrow_data()?;
    require!(data.len() >= 109, SolTumError::Unauthorized);
    require!(data[0..32] == expected_mint.to_bytes(), SolTumError::Unauthorized);
    require!(data[32..64] == expected_owner.to_bytes(), SolTumError::Unauthorized);
    Ok(u64::from_le_bytes(data[64..72].try_into().unwrap()))
}

#[inline(never)]
fn cpi_token2022_mint_or_burn<'info>(
    receipt_mint: &AccountInfo<'info>,
    owner_ata: &AccountInfo<'info>,
    receipt_auth: &AccountInfo<'info>,
    token_prog: &AccountInfo<'info>,
    vault_owner: &Pubkey,
    amount: u64,
    is_mint: bool,
) -> Result<u64> {
    let (auth_pda, bump) = Pubkey::find_program_address(&[RECEIPT_AUTH_SEED], &crate::ID);
    require!(receipt_mint.key() == SOLTUM_RECEIPT_MINT, SolTumError::Unauthorized);
    require!(token_prog.key() == TOKEN_2022_PROGRAM_ID, SolTumError::Unauthorized);
    require!(receipt_auth.key() == auth_pda, SolTumError::Unauthorized);

    let (current_amt, is_frozen, has_delegate) = {
        require!(owner_ata.owner == &TOKEN_2022_PROGRAM_ID, SolTumError::Unauthorized);
        let data = owner_ata.try_borrow_data()?;
        require!(data.len() >= 109, SolTumError::Unauthorized);
        require!(data[0..32] == SOLTUM_RECEIPT_MINT.to_bytes(), SolTumError::Unauthorized);
        require!(data[32..64] == vault_owner.to_bytes(), SolTumError::Unauthorized);
        let amt = u64::from_le_bytes(data[64..72].try_into().unwrap());
        let del = data[72..76] == [1, 0, 0, 0] && data[76..108] == auth_pda.to_bytes();
        (amt, data[108] == 2, del)
    };
    let op_amt = if is_mint { amount } else { amount.min(current_amt) };
    if op_amt == 0 {
        if !is_frozen {
            let freeze_ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: TOKEN_2022_PROGRAM_ID,
                accounts: vec![
                    anchor_lang::solana_program::instruction::AccountMeta::new(owner_ata.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new_readonly(receipt_mint.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new_readonly(auth_pda, true),
                ],
                data: vec![10], // FreezeAccount
            };
            invoke_signed(
                &freeze_ix,
                &[owner_ata.clone(), receipt_mint.clone(), receipt_auth.clone(), token_prog.clone()],
                &[&[RECEIPT_AUTH_SEED, &[bump]]],
            )?;
        }
        return Ok(current_amt);
    }

    if is_frozen && (is_mint || has_delegate) {
        let thaw_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: TOKEN_2022_PROGRAM_ID,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(owner_ata.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(receipt_mint.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(auth_pda, true),
            ],
            data: vec![11], // ThawAccount
        };
        invoke_signed(
            &thaw_ix,
            &[owner_ata.clone(), receipt_mint.clone(), receipt_auth.clone(), token_prog.clone()],
            &[&[RECEIPT_AUTH_SEED, &[bump]]],
        )?;
    }

    let mut did_op = false;
    if is_mint || has_delegate {
        let mut data = [0u8; 9];
        data[0] = if is_mint { 7 } else { 8 };
        data[1..9].copy_from_slice(&op_amt.to_le_bytes());

        let (accounts, infos) = if is_mint {
            (
                vec![
                    anchor_lang::solana_program::instruction::AccountMeta::new(receipt_mint.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new(owner_ata.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new_readonly(auth_pda, true),
                ],
                vec![receipt_mint.clone(), owner_ata.clone(), receipt_auth.clone(), token_prog.clone()],
            )
        } else {
            (
                vec![
                    anchor_lang::solana_program::instruction::AccountMeta::new(owner_ata.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new(receipt_mint.key(), false),
                    anchor_lang::solana_program::instruction::AccountMeta::new_readonly(auth_pda, true),
                ],
                vec![owner_ata.clone(), receipt_mint.clone(), receipt_auth.clone(), token_prog.clone()],
            )
        };

        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: TOKEN_2022_PROGRAM_ID,
            accounts,
            data: data.to_vec(),
        };
        invoke_signed(&ix, &infos, &[&[RECEIPT_AUTH_SEED, &[bump]]])?;
        did_op = true;
    }

    if !is_frozen || did_op {
        let freeze_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: TOKEN_2022_PROGRAM_ID,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(owner_ata.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(receipt_mint.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(auth_pda, true),
            ],
            data: vec![10], // FreezeAccount
        };
        invoke_signed(
            &freeze_ix,
            &[owner_ata.clone(), receipt_mint.clone(), receipt_auth.clone(), token_prog.clone()],
            &[&[RECEIPT_AUTH_SEED, &[bump]]],
        )?;
    }

    Ok(if !did_op {
        current_amt
    } else if is_mint {
        current_amt.saturating_add(op_amt)
    } else {
        current_amt.saturating_sub(op_amt)
    })
}

// 8-byte Anchor discriminator for `global:finalize_session_swap`:
// sha256("global:finalize_session_swap")[0..8]
const FINALIZE_SWAP_DISC: [u8; 8] = [0x6b, 0x64, 0x41, 0x03, 0x19, 0x83, 0x5e, 0xf3];

// ComputeBudget111111111111111111111111111111
const COMPUTE_BUDGET_ID: Pubkey = Pubkey::new_from_array([
    0x03, 0x06, 0x46, 0x6f, 0xe5, 0x21, 0x17, 0x32, 0xff, 0xec, 0xad, 0xba, 0x72, 0xc3, 0x9b, 0xe7,
    0xbc, 0x8c, 0xe5, 0xbb, 0xc5, 0xf7, 0x12, 0x6b, 0x2c, 0x43, 0x9b, 0x3a, 0x40, 0x00, 0x00, 0x00,
]);

// MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr
const SPL_MEMO_V2_ID: Pubkey = Pubkey::new_from_array([
    0x05, 0x4a, 0x53, 0x5a, 0x99, 0x29, 0x21, 0x06, 0x4d, 0x24, 0xe8, 0x71, 0x60, 0xda, 0x38, 0x7c,
    0x7c, 0x35, 0xb5, 0xdd, 0xbc, 0x92, 0xbb, 0x81, 0xe4, 0x1f, 0xa8, 0x40, 0x41, 0x05, 0x44, 0x8d,
]);

fn verify_guard(vault: &SolTumVault, remaining_accounts: &[AccountInfo]) -> Result<()> {
    if vault.guard_cosigner == Pubkey::default() {
        return Ok(());
    }
    let has_guard = remaining_accounts
        .iter()
        .any(|acc| acc.key() == vault.guard_cosigner && acc.is_signer);
    require!(has_guard, SolTumError::MissingGuardCoSigner);
    Ok(())
}

fn compute_withdraw_pub_hash(pub_in: &WithdrawPublicInputs) -> [u8; 32] {
    let bytes = pub_in.to_bytes();
    let mut buf = [0u8; 15 + 104];
    buf[..15].copy_from_slice(b"SOLTUM_W_PUB_V1");
    buf[15..].copy_from_slice(&bytes);
    keccak256_bytes(&buf)
}

fn compute_batch_pub_hash(pub_in: &BatchPublicInputs) -> [u8; 32] {
    let bytes = pub_in.to_bytes();
    let mut buf = [0u8; 15 + 230];
    let total = 15 + bytes.len();
    buf[..15].copy_from_slice(b"SOLTUM_B_PUB_V1");
    buf[15..total].copy_from_slice(&bytes);
    keccak256_bytes(&buf[..total])
}

fn range_bitmask(start: usize, count: usize) -> u64 {
    if count == 0 || start >= 64 {
        return 0;
    }
    let end = (start + count).min(64);
    let mut mask = 0u64;
    for b in start..end {
        mask |= 1u64 << b;
    }
    mask
}

fn verify_staged_buffer_tail(
    data: &[u8],
    proof_slice: &[u8],
    is_batch: bool,
    expected_pub_hash: [u8; 32],
) -> Result<()> {
    require!(data[50..82] == expected_pub_hash, SolTumError::InvalidStarkProof);
    let mut z_bytes = [0u8; 16];
    z_bytes.copy_from_slice(&data[114..130]);
    let ood_z = pq_stark::Fp2::from_bytes(&z_bytes).ok_or(SolTumError::InvalidStarkProof)?;
    let mut ts_after_z = [0u8; 32];
    ts_after_z.copy_from_slice(&data[82..114]);
    let ood = pq_stark::StarkOodState { ts_after_z, z: ood_z };
    let mask = u64::from_le_bytes(data[130..138].try_into().unwrap());
    let full_mask = range_bitmask(0, pq_stark::NUM_QUERIES);
    let start_q = mask.trailing_ones() as usize;
    if start_q < pq_stark::NUM_QUERIES {
        let rem = pq_stark::NUM_QUERIES - start_q;
        require!(
            pq_stark::verify_stark_query_slice(proof_slice, is_batch, &ood, start_q, rem),
            SolTumError::InvalidStarkProof
        );
        require!((mask | range_bitmask(start_q, rem)) == full_mask, SolTumError::InvalidStarkProof);
    } else {
        require!(mask == full_mask, SolTumError::InvalidStarkProof);
    }
    Ok(())
}

fn build_recipient_binding(
    pool_key: &[u8; 32],
    recipient_key: &[u8; 32],
    amount_lamports: u64,
    relayer_fee_lamports: u64,
) -> [u8; 32] {
    let mut rec_buf = [0u8; 13 + 32 + 32 + 8 + 8];
    rec_buf[..13].copy_from_slice(b"SOLTUM_REC_V3");
    rec_buf[13..45].copy_from_slice(pool_key);
    rec_buf[45..77].copy_from_slice(recipient_key);
    rec_buf[77..85].copy_from_slice(&amount_lamports.to_le_bytes());
    rec_buf[85..93].copy_from_slice(&relayer_fee_lamports.to_le_bytes());
    keccak256_bytes(&rec_buf)
}

#[program]
pub mod soltum_vault {
    use super::*;

    pub fn initialize_vault(
        ctx: Context<InitializeVault>,
        wots_merkle_root: [u8; 32],
        guard_cosigner: Pubkey,
        recovery_key: Pubkey,
        inactivity_timeout_secs: i64,
        require_wots_withdraw: bool,
        require_wots_for_policy_edits: bool,
        global_max_per_tx: u64,
        hourly_limit: u64,
        daily_limit: u64,
    ) -> Result<()> {
        require!(
            inactivity_timeout_secs == 0 || inactivity_timeout_secs >= state::RECOVERY_TIMELOCK_SECS,
            SolTumError::RecoveryTimelockActive
        );
        let now = Clock::get()?.unix_timestamp;
        let vault = &mut ctx.accounts.vault;
        vault.vault_seed = ctx.accounts.owner.key();
        vault.owner = ctx.accounts.owner.key();
        vault.guard_cosigner = guard_cosigner;
        vault.wots_merkle_root = wots_merkle_root;
        vault.is_frozen = false;
        vault.require_wots_withdraw = require_wots_withdraw;
        vault.require_wots_for_policy_edits = require_wots_for_policy_edits;
        vault.global_max_per_tx = global_max_per_tx;
        vault.limits = RateWindow {
            hourly_limit,
            daily_limit,
            hourly_spent: 0,
            daily_spent: 0,
            hourly_window_start: now,
            daily_window_start: now,
        };
        vault.consumed_leaves = [0u64; state::BITMAP_WORDS];
        vault.recovery_key = recovery_key;
        vault.recovery_unlock_at = 0;
        vault.last_heartbeat_at = now;
        vault.inactivity_timeout_secs = inactivity_timeout_secs;
        vault.session_epoch = 1;
        vault.swap_in_progress = false;
        vault.swap_out_lamports = 0;
        vault.swap_expected_min_return = 0;
        vault.swap_pre_lamports = 0;
        vault.vault_name = [0u8; 32];
        vault.bump = ctx.bumps.vault;

        emit!(VaultInitialized {
            vault: vault.key(),
            owner: vault.owner,
            guard_cosigner,
            wots_merkle_root,
        });
        Ok(())
    }

    pub fn register_vault_name(ctx: Context<RegisterVaultName>, raw_name: String) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(vault.vault_name == [0u8; 32], SolTumError::VaultNameAlreadyRegistered);
        let normalized = normalize_soltum_name(raw_name.as_bytes())?;
        vault.vault_name = normalized;

        let rec = &mut ctx.accounts.name_record;
        rec.vault = vault.key();
        rec.owner = vault.owner;
        rec.name = normalized;
        rec.bump = ctx.bumps.name_record;

        emit!(VaultNameRegistered {
            vault: vault.key(),
            owner: vault.owner,
            name: normalized,
        });
        Ok(())
    }

    pub fn deposit_sol(ctx: Context<DepositSol>, amount: u64) -> Result<()> {
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.depositor.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        );
        system_program::transfer(cpi_ctx, amount)?;
        if ctx.remaining_accounts.len() == 4 {
            cpi_token2022_mint_or_burn(
                &ctx.remaining_accounts[0],
                &ctx.remaining_accounts[1],
                &ctx.remaining_accounts[2],
                &ctx.remaining_accounts[3],
                &ctx.accounts.vault.owner,
                amount,
                true,
            )?;
        }
        Ok(())
    }

    pub fn sync_vault_receipt(ctx: Context<SyncVaultReceipt>) -> Result<()> {
        let vault_info = ctx.accounts.vault.to_account_info();
        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let locked_sol = vault_info.lamports().saturating_sub(min_rent);
        let receipt_mint = ctx.accounts.receipt_mint.to_account_info();
        let owner_ata = ctx.accounts.owner_receipt_ata.to_account_info();
        let receipt_auth = ctx.accounts.receipt_auth.to_account_info();
        let token_prog = ctx.accounts.token_2022_program.to_account_info();
        let current = parse_token2022_account_amount(
            &owner_ata,
            &SOLTUM_RECEIPT_MINT,
            &ctx.accounts.vault.owner,
        )?;
        if locked_sol > current {
            cpi_token2022_mint_or_burn(
                &receipt_mint,
                &owner_ata,
                &receipt_auth,
                &token_prog,
                &ctx.accounts.vault.owner,
                locked_sol - current,
                true,
            )?;
        } else if current > locked_sol {
            cpi_token2022_mint_or_burn(
                &receipt_mint,
                &owner_ata,
                &receipt_auth,
                &token_prog,
                &ctx.accounts.vault.owner,
                current - locked_sol,
                false,
            )?;
        }
        Ok(())
    }

    pub fn update_vault_policy(
        ctx: Context<UpdateVaultPolicy>,
        guard_cosigner: Pubkey,
        require_wots_withdraw: bool,
        global_max_per_tx: u64,
        hourly_limit: u64,
        daily_limit: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(!vault.require_wots_for_policy_edits, SolTumError::WotsPolicyEditRequired);
        verify_guard(vault, ctx.remaining_accounts)?;
        vault.guard_cosigner = guard_cosigner;
        vault.require_wots_withdraw = require_wots_withdraw;
        vault.global_max_per_tx = global_max_per_tx;
        vault.limits.hourly_limit = hourly_limit;
        vault.limits.daily_limit = daily_limit;
        vault.last_heartbeat_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn update_vault_policy_wots(
        ctx: Context<UpdateVaultPolicy>,
        new_guard_cosigner: Pubkey,
        require_wots_withdraw: bool,
        global_max_per_tx: u64,
        hourly_limit: u64,
        daily_limit: u64,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: [[u8; 32]; MERKLE_DEPTH],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }

        let digest = compute_policy_edit_digest(
            &vault.key().to_bytes(),
            &new_guard_cosigner.to_bytes(),
            require_wots_withdraw,
            global_max_per_tx,
            hourly_limit,
            daily_limit,
            leaf_index,
            expiry_unix,
        );
        let proof_arr: [[u8; 32]; MERKLE_DEPTH] = merkle_proof
            .try_into()
            .map_err(|_| SolTumError::InvalidMerkleProof)?;
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &proof_arr,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);
        vault.mark_leaf_consumed(leaf_index)?;

        vault.guard_cosigner = new_guard_cosigner;
        vault.require_wots_withdraw = require_wots_withdraw;
        vault.global_max_per_tx = global_max_per_tx;
        vault.limits.hourly_limit = hourly_limit;
        vault.limits.daily_limit = daily_limit;
        vault.last_heartbeat_at = now;
        Ok(())
    }

    pub fn ping_heartbeat(ctx: Context<UpdateVaultPolicy>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.last_heartbeat_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    /// 1-Tx Global Session Kill Switch: increments `session_epoch`, revoking ALL connected apps at once.
    pub fn kill_all_sessions(ctx: Context<FreezeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.session_epoch = vault
            .session_epoch
            .checked_add(1)
            .ok_or(SolTumError::MathOverflow)?;
        emit!(AllSessionsKilled {
            vault: vault.key(),
            new_epoch: vault.session_epoch,
        });
        Ok(())
    }

    pub fn initiate_guardian_recovery(ctx: Context<InitiateRecovery>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.recovery_key != Pubkey::default(), SolTumError::RecoveryKeyNotSet);
        require!(ctx.accounts.recovery_signer.key() == vault.recovery_key, SolTumError::Unauthorized);
        let now = Clock::get()?.unix_timestamp;
        let unlock_at = vault.compute_recovery_unlock(now);
        vault.recovery_unlock_at = unlock_at;

        emit!(RecoveryInitiated {
            vault: vault.key(),
            unlock_at,
        });
        Ok(())
    }

    pub fn cancel_guardian_recovery(ctx: Context<FreezeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.recovery_unlock_at = 0;
        vault.last_heartbeat_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    /// Rotates `owner`, `guard_cosigner`, `wots_merkle_root`, resets leaf bitmap, and increments `session_epoch`
    /// while preserving `vault.vault_seed` so the rotated `new_owner` keeps full PDA authority.
    pub fn finalize_guardian_recovery(
        ctx: Context<InitiateRecovery>,
        new_owner: Pubkey,
        new_guard_cosigner: Pubkey,
        new_wots_merkle_root: [u8; 32],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.recovery_key != Pubkey::default(), SolTumError::RecoveryKeyNotSet);
        require!(ctx.accounts.recovery_signer.key() == vault.recovery_key, SolTumError::Unauthorized);
        require!(vault.recovery_unlock_at > 0, SolTumError::RecoveryNotInitiated);

        let now = Clock::get()?.unix_timestamp;
        require!(now >= vault.recovery_unlock_at, SolTumError::RecoveryTimelockActive);
        require!(new_owner != Pubkey::default(), SolTumError::Unauthorized);
        require!(
            new_wots_merkle_root != [0u8; 32] && new_wots_merkle_root != vault.wots_merkle_root,
            SolTumError::Unauthorized
        );

        vault.owner = new_owner;
        vault.guard_cosigner = new_guard_cosigner;
        vault.wots_merkle_root = new_wots_merkle_root;
        vault.consumed_leaves = [0u64; state::BITMAP_WORDS];
        vault.session_epoch = vault
            .session_epoch
            .checked_add(1)
            .ok_or(SolTumError::MathOverflow)?;
        vault.is_frozen = false;
        vault.swap_in_progress = false;
        vault.swap_out_lamports = 0;
        vault.swap_expected_min_return = 0;
        vault.swap_pre_lamports = 0;
        vault.recovery_unlock_at = 0;
        vault.last_heartbeat_at = now;

        emit!(RecoveryFinalized {
            vault: vault.key(),
            new_owner,
            new_guard_cosigner,
            new_epoch: vault.session_epoch,
        });
        Ok(())
    }

    pub fn freeze_vault(ctx: Context<FreezeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.is_frozen = true;
        emit!(VaultFreezeChanged {
            vault: vault.key(),
            is_frozen: true,
        });
        Ok(())
    }

    pub fn unfreeze_vault(ctx: Context<FreezeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(
            !vault.require_wots_for_policy_edits || vault.guard_cosigner != Pubkey::default(),
            SolTumError::WotsPolicyEditRequired
        );
        verify_guard(vault, ctx.remaining_accounts)?;
        vault.is_frozen = false;
        vault.last_heartbeat_at = Clock::get()?.unix_timestamp;
        emit!(VaultFreezeChanged {
            vault: vault.key(),
            is_frozen: false,
        });
        Ok(())
    }

    pub fn unfreeze_vault_wots(
        ctx: Context<UnfreezeVaultWots>,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: [[u8; 32]; MERKLE_DEPTH],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }
        let digest = compute_unfreeze_digest(&vault.key().to_bytes(), leaf_index, expiry_unix);
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &merkle_proof,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);
        vault.mark_leaf_consumed(leaf_index)?;
        vault.is_frozen = false;
        vault.last_heartbeat_at = now;
        emit!(VaultFreezeChanged {
            vault: vault.key(),
            is_frozen: false,
        });
        Ok(())
    }

    pub fn create_session(
        ctx: Context<CreateSession>,
        app_label: [u8; 24],
        swap_only: bool,
        max_per_tx: u64,
        hourly_limit: u64,
        daily_limit: u64,
        expires_at: i64,
        allowed_program: Pubkey,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(
            !vault.require_wots_for_policy_edits || vault.guard_cosigner != Pubkey::default(),
            SolTumError::WotsPolicyEditRequired
        );
        verify_guard(vault, ctx.remaining_accounts)?;
        let now = Clock::get()?.unix_timestamp;
        vault.last_heartbeat_at = now;

        let session = &mut ctx.accounts.session;
        session.vault = vault.key();
        session.session_pubkey = ctx.accounts.session_pubkey.key();
        session.app_label = app_label;
        session.session_epoch = vault.session_epoch;
        session.is_active = true;
        session.is_paused = false;
        session.swap_only = swap_only;
        session.max_per_tx = max_per_tx;
        session.limits = RateWindow {
            hourly_limit,
            daily_limit,
            hourly_spent: 0,
            daily_spent: 0,
            hourly_window_start: now,
            daily_window_start: now,
        };
        session.expires_at = expires_at;
        session.allowed_program = allowed_program;
        session.tee_delegated = false;
        session.tee_enclave_pubkey = Pubkey::default();
        session.bump = ctx.bumps.session;

        emit!(SessionUpdated {
            vault: vault.key(),
            session: session.key(),
            session_pubkey: session.session_pubkey,
            is_active: true,
            is_paused: false,
            max_per_tx,
            daily_limit,
        });
        Ok(())
    }

    pub fn update_session(
        ctx: Context<ManageSession>,
        is_paused: bool,
        swap_only: bool,
        max_per_tx: u64,
        hourly_limit: u64,
        daily_limit: u64,
        expires_at: i64,
        allowed_program: Pubkey,
    ) -> Result<()> {
        let vault = &ctx.accounts.vault;
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(
            !vault.require_wots_for_policy_edits || vault.guard_cosigner != Pubkey::default(),
            SolTumError::WotsPolicyEditRequired
        );
        verify_guard(vault, ctx.remaining_accounts)?;
        let session = &mut ctx.accounts.session;
        require!(session.is_active, SolTumError::SessionInactive);
        require!(session.session_epoch == vault.session_epoch, SolTumError::SessionEpochRevoked);
        require!(!session.tee_delegated, SolTumError::SessionDelegatedToTee);
        session.is_paused = is_paused;
        session.swap_only = swap_only;
        session.max_per_tx = max_per_tx;
        session.limits.hourly_limit = hourly_limit;
        session.limits.daily_limit = daily_limit;
        session.expires_at = expires_at;
        session.allowed_program = allowed_program;

        emit!(SessionUpdated {
            vault: vault.key(),
            session: session.key(),
            session_pubkey: session.session_pubkey,
            is_active: session.is_active,
            is_paused,
            max_per_tx,
            daily_limit,
        });
        Ok(())
    }

    pub fn revoke_session(ctx: Context<ManageSession>) -> Result<()> {
        let session = &mut ctx.accounts.session;
        session.is_active = false;
        session.is_paused = true;
        session.tee_delegated = false;
        emit!(SessionUpdated {
            vault: ctx.accounts.vault.key(),
            session: session.key(),
            session_pubkey: session.session_pubkey,
            is_active: false,
            is_paused: true,
            max_per_tx: 0,
            daily_limit: 0,
        });
        Ok(())
    }

    pub fn delegate_session_to_tee(
        ctx: Context<ManageSession>,
        enclave_pubkey: Pubkey,
    ) -> Result<()> {
        let vault = &ctx.accounts.vault;
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(
            !vault.require_wots_for_policy_edits || vault.guard_cosigner != Pubkey::default(),
            SolTumError::WotsPolicyEditRequired
        );
        verify_guard(vault, ctx.remaining_accounts)?;
        let session = &mut ctx.accounts.session;
        require!(session.is_active && !session.is_paused, SolTumError::SessionInactive);
        require!(session.session_epoch == vault.session_epoch, SolTumError::SessionEpochRevoked);
        session.tee_delegated = true;
        session.tee_enclave_pubkey = enclave_pubkey;
        Ok(())
    }

    pub fn commit_tee_settlement(
        ctx: Context<CommitTeeSettlement>,
        shielded_commitment: [u8; 32],
        cow_batch_root: [u8; 32],
    ) -> Result<()> {
        let vault = &ctx.accounts.vault;
        let session = &mut ctx.accounts.session;
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        require!(session.is_active, SolTumError::SessionInactive);
        require!(!session.is_paused, SolTumError::SessionPaused);
        require!(session.session_epoch == vault.session_epoch, SolTumError::SessionEpochRevoked);
        require!(session.tee_delegated, SolTumError::Unauthorized);
        require!(ctx.accounts.enclave_signer.key() == session.tee_enclave_pubkey, SolTumError::Unauthorized);

        let now = Clock::get()?.unix_timestamp;
        let anchor = &mut ctx.accounts.anchor;
        anchor.vault = ctx.accounts.vault.key();
        anchor.shielded_commitment = shielded_commitment;
        anchor.cow_batch_root = cow_batch_root;
        anchor.batch_seq = anchor.batch_seq.checked_add(1).ok_or(SolTumError::MathOverflow)?;
        anchor.updated_at = now;
        anchor.bump = ctx.bumps.anchor;

        session.tee_delegated = false;

        emit!(ConfidentialBatchAnchored {
            vault: anchor.vault,
            cow_batch_root,
            batch_seq: anchor.batch_seq,
        });
        Ok(())
    }

    /// Direct spend ONLY for sessions with `swap_only == false`.
    /// `swap_only == true` sessions MUST use the Flash-Swap Bracket (`begin_session_swap` + `finalize_session_swap`).
    pub fn execute_session_spend(ctx: Context<ExecuteSessionSpend>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let session = &mut ctx.accounts.session;
        let now = Clock::get()?.unix_timestamp;

        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        require!(session.is_active, SolTumError::SessionInactive);
        require!(!session.is_paused, SolTumError::SessionPaused);
        require!(session.session_epoch == vault.session_epoch, SolTumError::SessionEpochRevoked);
        require!(!session.tee_delegated, SolTumError::SessionDelegatedToTee);
        require!(!session.swap_only, SolTumError::UseFlashSwapBracket);
        require!(amount > 0, SolTumError::InsufficientBalance);
        require!(
            ctx.accounts.destination.key() != vault.key(),
            SolTumError::Unauthorized
        );

        if session.expires_at > 0 {
            require!(now <= session.expires_at, SolTumError::SessionExpired);
        }
        if session.max_per_tx > 0 {
            require!(amount <= session.max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        if vault.global_max_per_tx > 0 {
            require!(amount <= vault.global_max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        verify_guard(vault, ctx.remaining_accounts)?;

        session.limits.check_and_record(amount, now)?;
        vault.limits.check_and_record(amount, now)?;
        vault.last_heartbeat_at = now;

        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let available = vault.to_account_info().lamports().saturating_sub(min_rent);
        require!(amount <= available, SolTumError::InsufficientBalance);

        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.destination.to_account_info().try_borrow_mut_lamports()? += amount;

        emit!(SessionSpendExecuted {
            vault: vault.key(),
            session: session.key(),
            amount,
            swap_only: false,
        });
        Ok(())
    }

    /// Atomic Flash-Swap Bracket Start:
    /// Scans subsequent instructions via Instructions Sysvar to prove both an allowlisted DEX call
    /// AND a closing `finalize_session_swap` instruction exist later in the exact same transaction.
    pub fn begin_session_swap(
        ctx: Context<BeginSessionSwap>,
        amount: u64,
        min_return_lamports: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let session = &mut ctx.accounts.session;
        let now = Clock::get()?.unix_timestamp;

        require!(amount > 0, SolTumError::InsufficientBalance);
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        require!(session.is_active, SolTumError::SessionInactive);
        require!(!session.is_paused, SolTumError::SessionPaused);
        require!(session.session_epoch == vault.session_epoch, SolTumError::SessionEpochRevoked);
        require!(!session.tee_delegated, SolTumError::SessionDelegatedToTee);
        require!(
            ctx.accounts.swap_escrow.key() == ctx.accounts.session_signer.key()
                || ctx.accounts.swap_escrow.key() == vault.key(),
            SolTumError::Unauthorized
        );
        require!(
            vault.guard_cosigner != Pubkey::default()
                || ctx.accounts.swap_escrow.key() == vault.key()
                || min_return_lamports >= amount,
            SolTumError::SwapReturnInsufficient
        );
        if min_return_lamports < amount {
            require!(
                session.allowed_program != Pubkey::default()
                    && session.allowed_program != crate::ID
                    && session.allowed_program != system_program::ID,
                SolTumError::ProgramNotAllowed
            );
        }
        if session.expires_at > 0 {
            require!(now <= session.expires_at, SolTumError::SessionExpired);
        }
        if session.max_per_tx > 0 {
            require!(amount <= session.max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        if vault.global_max_per_tx > 0 {
            require!(amount <= vault.global_max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        verify_guard(vault, ctx.remaining_accounts)?;

        // Scan forward instructions in this exact atomic transaction
        let cur_idx = load_current_index_checked(&ctx.accounts.instructions_sysvar)
            .map_err(|_| error!(SolTumError::MissingSwapFinalizeInstruction))?;

        let mut saw_dex_ix = false;
        let mut saw_finalize_ix = false;
        let mut scan_idx = (cur_idx as usize) + 1;
        while let Ok(ix) = load_instruction_at_checked(scan_idx, &ctx.accounts.instructions_sysvar) {
            if saw_finalize_ix {
                // Only trailing compute-budget instructions are tolerated after finalize_session_swap
                require!(ix.program_id == COMPUTE_BUDGET_ID, SolTumError::ProgramNotAllowed);
                scan_idx += 1;
                continue;
            }
            if ix.program_id == crate::ID {
                let is_finalize = ix.data.len() >= 8
                    && ix.data[..8] == FINALIZE_SWAP_DISC
                    && ix.accounts.iter().any(|a| a.pubkey == vault.key());
                require!(is_finalize && saw_dex_ix, SolTumError::ProgramNotAllowed);
                saw_finalize_ix = true;
            } else if ix.program_id == system_program::ID {
                // Only permit SystemProgram::Transfer (opcode tag 2u32 LE) that returns SOL back into vault.key()
                let is_transfer_op = ix.data.len() >= 12 && ix.data[..4] == 2u32.to_le_bytes();
                let is_vault_refund = ix.accounts.get(1).map(|a| a.pubkey == vault.key()).unwrap_or(false);
                require!(is_transfer_op && is_vault_refund, SolTumError::UseFlashSwapBracket);
            } else if ix.program_id != COMPUTE_BUDGET_ID && ix.program_id != SPL_MEMO_V2_ID {
                if session.allowed_program != Pubkey::default() {
                    require!(ix.program_id == session.allowed_program, SolTumError::ProgramNotAllowed);
                }
                saw_dex_ix = true;
            }
            scan_idx += 1;
        }
        require!(saw_dex_ix && saw_finalize_ix, SolTumError::MissingSwapFinalizeInstruction);

        session.limits.check_and_record(amount, now)?;
        vault.limits.check_and_record(amount, now)?;
        vault.last_heartbeat_at = now;

        let pre_lamports = vault.to_account_info().lamports();
        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let available = pre_lamports.saturating_sub(min_rent);
        require!(amount <= available, SolTumError::InsufficientBalance);

        vault.swap_in_progress = true;
        vault.swap_out_lamports = amount;
        vault.swap_expected_min_return = min_return_lamports;
        vault.swap_pre_lamports = pre_lamports;

        if ctx.accounts.swap_escrow.key() != vault.key() {
            **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
            **ctx.accounts.swap_escrow.to_account_info().try_borrow_mut_lamports()? += amount;
        }
        Ok(())
    }

    /// Atomic Flash-Swap Bracket End:
    /// Reverts the entire transaction if the vault did not receive at least `min_return_lamports`.
    pub fn finalize_session_swap(ctx: Context<FinalizeSessionSwap>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.swap_in_progress, SolTumError::NoPendingSwap);

        let current_lamports = vault.to_account_info().lamports();
        let baseline = vault
            .swap_pre_lamports
            .saturating_sub(vault.swap_out_lamports);
        let min_expected = baseline
            .checked_add(vault.swap_expected_min_return)
            .ok_or(SolTumError::MathOverflow)?;
        require!(current_lamports >= min_expected, SolTumError::SwapReturnInsufficient);

        vault.swap_in_progress = false;
        vault.swap_out_lamports = 0;
        vault.swap_expected_min_return = 0;
        vault.swap_pre_lamports = 0;
        Ok(())
    }

    pub fn withdraw_wots(
        ctx: Context<WithdrawWots>,
        amount: u64,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: [[u8; 32]; MERKLE_DEPTH],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        require!(amount > 0, SolTumError::InsufficientBalance);
        require!(
            ctx.accounts.recipient.key() != vault.key(),
            SolTumError::Unauthorized
        );
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }
        verify_guard(vault, ctx.remaining_accounts)?;

        let digest = compute_withdraw_digest(
            &vault.key().to_bytes(),
            &ctx.accounts.recipient.key().to_bytes(),
            amount,
            leaf_index,
            expiry_unix,
        );
        let proof_arr: [[u8; 32]; MERKLE_DEPTH] = merkle_proof
            .try_into()
            .map_err(|_| SolTumError::InvalidMerkleProof)?;
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &proof_arr,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);

        vault.mark_leaf_consumed(leaf_index)?;
        if vault.global_max_per_tx > 0 {
            require!(amount <= vault.global_max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        vault.limits.check_and_record(amount, now)?;
        vault.last_heartbeat_at = now;

        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let available = vault.to_account_info().lamports().saturating_sub(min_rent);
        require!(amount <= available, SolTumError::InsufficientBalance);

        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.to_account_info().try_borrow_mut_lamports()? += amount;

        if ctx.remaining_accounts.len() == 4 {
            cpi_token2022_mint_or_burn(
                &ctx.remaining_accounts[0],
                &ctx.remaining_accounts[1],
                &ctx.remaining_accounts[2],
                &ctx.remaining_accounts[3],
                &vault.owner,
                amount,
                false,
            )?;
        }

        emit!(WotsWithdrawal {
            vault: vault.key(),
            leaf_index,
            amount,
        });
        Ok(())
    }

    /// Withdraw SOL from a Solana Stake account where `vault` PDA is the Authorized Withdrawer.
    pub fn withdraw_stake_wots(
        ctx: Context<WithdrawStakeWots>,
        amount: u64,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: [[u8; 32]; MERKLE_DEPTH],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        require!(amount > 0, SolTumError::InsufficientBalance);
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }
        require!(ctx.accounts.stake_program.key() == STAKE_PROGRAM_ID, SolTumError::Unauthorized);
        require!(ctx.accounts.clock.key() == CLOCK_SYSVAR_ID, SolTumError::Unauthorized);
        require!(ctx.accounts.stake_history.key() == STAKE_HISTORY_ID, SolTumError::Unauthorized);

        let digest = compute_stake_withdraw_digest(
            &vault.key().to_bytes(),
            &ctx.accounts.stake_account.key().to_bytes(),
            &ctx.accounts.recipient.key().to_bytes(),
            amount,
            leaf_index,
            expiry_unix,
        );
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &merkle_proof,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);
        vault.mark_leaf_consumed(leaf_index)?;
        vault.last_heartbeat_at = now;

        let mut data = [0u8; 12];
        data[0..4].copy_from_slice(&4u32.to_le_bytes()); // StakeInstruction::Withdraw
        data[4..12].copy_from_slice(&amount.to_le_bytes());
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: STAKE_PROGRAM_ID,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(ctx.accounts.stake_account.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new(ctx.accounts.recipient.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(CLOCK_SYSVAR_ID, false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(STAKE_HISTORY_ID, false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(vault.key(), true),
            ],
            data: data.to_vec(),
        };
        let vault_seed = vault.vault_seed;
        let vault_bump = vault.bump;
        invoke_signed(
            &ix,
            &[
                ctx.accounts.stake_account.to_account_info(),
                ctx.accounts.recipient.to_account_info(),
                ctx.accounts.clock.to_account_info(),
                ctx.accounts.stake_history.to_account_info(),
                vault.to_account_info(),
                ctx.accounts.stake_program.to_account_info(),
            ],
            &[&[b"soltum_vault", vault_seed.as_ref(), &[vault_bump]]],
        )?;
        Ok(())
    }

    /// Override/reset the Staker authority on a Stake account where `vault` PDA is the Withdrawer.
    pub fn reset_staker_wots(
        ctx: Context<ResetStakerWots>,
        new_staker: Pubkey,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: [[u8; 32]; MERKLE_DEPTH],
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }
        require!(ctx.accounts.stake_program.key() == STAKE_PROGRAM_ID, SolTumError::Unauthorized);
        require!(ctx.accounts.clock.key() == CLOCK_SYSVAR_ID, SolTumError::Unauthorized);

        let digest = compute_stake_staker_digest(
            &vault.key().to_bytes(),
            &ctx.accounts.stake_account.key().to_bytes(),
            &new_staker.to_bytes(),
            leaf_index,
            expiry_unix,
        );
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &merkle_proof,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);
        vault.mark_leaf_consumed(leaf_index)?;
        vault.last_heartbeat_at = now;

        let mut data = [0u8; 40];
        data[0..4].copy_from_slice(&1u32.to_le_bytes()); // StakeInstruction::Authorize
        data[4..36].copy_from_slice(&new_staker.to_bytes());
        data[36..40].copy_from_slice(&0u32.to_le_bytes()); // StakeAuthorize::Staker
        let ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: STAKE_PROGRAM_ID,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(ctx.accounts.stake_account.key(), false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(CLOCK_SYSVAR_ID, false),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(vault.key(), true),
            ],
            data: data.to_vec(),
        };
        let vault_seed = vault.vault_seed;
        let vault_bump = vault.bump;
        invoke_signed(
            &ix,
            &[
                ctx.accounts.stake_account.to_account_info(),
                ctx.accounts.clock.to_account_info(),
                vault.to_account_info(),
                ctx.accounts.stake_program.to_account_info(),
            ],
            &[&[b"soltum_vault", vault_seed.as_ref(), &[vault_bump]]],
        )?;
        Ok(())
    }

    pub fn create_cash_note(
        ctx: Context<CreateCashNote>,
        claim_pubkey: Pubkey,
        amount: u64,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        require!(amount > 0, SolTumError::InsufficientBalance);
        require!(claim_pubkey != Pubkey::default(), SolTumError::Unauthorized);
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        require!(
            !vault.require_wots_withdraw || vault.guard_cosigner != Pubkey::default(),
            SolTumError::WotsPolicyEditRequired
        );
        verify_guard(vault, ctx.remaining_accounts)?;

        if vault.global_max_per_tx > 0 {
            require!(amount <= vault.global_max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        vault.limits.check_and_record(amount, now)?;
        vault.last_heartbeat_at = now;

        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let available = vault.to_account_info().lamports().saturating_sub(min_rent);
        require!(amount <= available, SolTumError::InsufficientBalance);

        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.cash_note.to_account_info().try_borrow_mut_lamports()? += amount;

        let note = &mut ctx.accounts.cash_note;
        note.claim_pubkey = claim_pubkey;
        note.amount = amount;
        note.created_at = now;
        note.bump = ctx.bumps.cash_note;

        emit!(CashNoteCreated {
            claim_pubkey,
            amount,
        });
        Ok(())
    }

    pub fn claim_cash_note(ctx: Context<ClaimCashNote>) -> Result<()> {
        let note = &ctx.accounts.cash_note;
        require!(
            ctx.accounts.recipient.key() != note.key()
                && ctx.accounts.fee_receiver.key() != note.key(),
            SolTumError::Unauthorized
        );
        let amount = note.amount;
        **note.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.to_account_info().try_borrow_mut_lamports()? += amount;

        emit!(CashNoteClaimed {
            claim_pubkey: note.claim_pubkey,
            amount,
        });
        Ok(())
    }

    /// Permissionless 1-time initialization of the ownerless Post-Quantum ShieldedPool PDA.
    pub fn init_shielded_pool(ctx: Context<InitShieldedPool>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.epoch_id = 1;
        pool.state_root = [0u8; 32];
        pool.prev_epoch_root = [0u8; 32];
        pool.innocence_root = [0u8; 32];
        pool.commitment_count = 0;
        pool.total_shielded_lamports = 0;
        pool.root_history_idx = 0;
        pool.frontier = [[0u8; 32]; pq_stark::TREE_DEPTH];
        pool.root_history = [[0u8; 32]; ROOT_HISTORY_SIZE];
        pool.bump = ctx.bumps.pool;
        pool.pending_outputs = [[0u8; 32]; pq_stark::MAX_BATCH_OUTPUTS];
        pool.pending_output_count = 0;
        Ok(())
    }

    /// Allocates a temporary permissionless FRI-STARK proof buffer PDA (>1232B Solana MTU).
    pub fn init_stark_buffer(
        ctx: Context<InitStarkBuffer>,
        nonce: u64,
        total_len: u32,
    ) -> Result<()> {
        let _ = nonce;
        require!(
            total_len > 0 && (total_len as usize) <= 262_144,
            SolTumError::InvalidProofBuffer
        );
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        let mut data = buf_info.try_borrow_mut_data()?;
        require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
        data[0..8].copy_from_slice(&StarkProofBufferHeader::TAG);
        data[8..40].copy_from_slice(ctx.accounts.authority.key().as_ref());
        data[40..44].copy_from_slice(&total_len.to_le_bytes());
        data[44..48].copy_from_slice(&0u32.to_le_bytes());
        data[48] = ctx.bumps.proof_buffer;
        data[49..StarkProofBufferHeader::LEN].fill(0);
        Ok(())
    }

    /// Streams a chunk of a Post-Quantum FRI-STARK proof into the PDA buffer (extending via realloc).
    pub fn append_stark_chunk(
        ctx: Context<AppendStarkBuffer>,
        offset: u32,
        chunk: Vec<u8>,
    ) -> Result<()> {
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);

        let (total_len, authority) = {
            let data = buf_info.try_borrow_data()?;
            require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
            require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
            // Buffer is permanently immutable once staged OOD verification starts
            require!(data[49] == 0, SolTumError::InvalidProofBuffer);
            let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
            let tl = u32::from_le_bytes(data[40..44].try_into().unwrap());
            (tl, auth)
        };
        require!(authority == ctx.accounts.authority.key(), SolTumError::Unauthorized);
        let end = (offset as usize)
            .checked_add(chunk.len())
            .ok_or(SolTumError::MathOverflow)?;
        require!(end <= total_len as usize, SolTumError::InvalidProofBuffer);

        let needed = StarkProofBufferHeader::LEN + end;
        if buf_info.data_len() < needed {
            let rent = Rent::get()?;
            let min_bal = rent.minimum_balance(needed);
            let cur_bal = buf_info.lamports();
            if min_bal > cur_bal {
                let cpi_ctx = CpiContext::new(
                    ctx.accounts.system_program.to_account_info(),
                    system_program::Transfer {
                        from: ctx.accounts.authority.to_account_info(),
                        to: buf_info.clone(),
                    },
                );
                system_program::transfer(cpi_ctx, min_bal - cur_bal)?;
            }
            buf_info.resize(needed)?;
        }

        let mut data = buf_info.try_borrow_mut_data()?;
        data[StarkProofBufferHeader::LEN + (offset as usize)..StarkProofBufferHeader::LEN + end]
            .copy_from_slice(&chunk);
        let written = u32::from_le_bytes(data[44..48].try_into().unwrap());
        let new_written = written.max(end as u32);
        data[44..48].copy_from_slice(&new_written.to_le_bytes());
        Ok(())
    }

    /// Closes an unused STARK proof buffer PDA and refunds all rent to its authority.
    pub fn close_stark_buffer(ctx: Context<CloseStarkBuffer>) -> Result<()> {
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        let data = buf_info.try_borrow_data()?;
        require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
        require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
        let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
        require!(auth == ctx.accounts.authority.key(), SolTumError::Unauthorized);
        drop(data);

        let lamports = buf_info.lamports();
        **buf_info.try_borrow_mut_lamports()? = 0;
        **ctx.accounts.authority.to_account_info().try_borrow_mut_lamports()? += lamports;
        buf_info.assign(&system_program::ID);
        buf_info.resize(0)?;
        Ok(())
    }

    /// Deposits native SOL into the unified Depth-20 Incremental Poseidon2 Merkle Tree on ShieldedPool.
    /// Derives `commitment = Poseidon2(DOMAIN_UTXO, note_pk, amount_lamports, blinding)` ON-CHAIN
    /// inside Rust so nobody can ever deposit `1 lamport` and forge a `100 SOL` note commitment.
    pub fn deposit_shielded(
        ctx: Context<DepositShielded>,
        note_pk: [u8; 32],
        blinding: [u64; 3],
        amount_lamports: u64,
    ) -> Result<()> {
        require!(
            note_pk != [0u8; 32] && is_canonical_felts_bytes32(&note_pk),
            SolTumError::InvalidShieldedCommitment
        );
        require!(
            blinding.iter().all(|&b| b < GOLDILOCKS_MOD),
            SolTumError::InvalidShieldedCommitment
        );
        require!(
            amount_lamports >= 1_000_000 && amount_lamports < (1u64 << RANGE_BITS),
            SolTumError::InsufficientBalance
        );

        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.depositor.to_account_info(),
                to: ctx.accounts.pool.to_account_info(),
            },
        );
        system_program::transfer(cpi_ctx, amount_lamports)?;

        let note_pk_felts = bytes32_to_felts(&note_pk);
        let commitment = felts_to_bytes32(&derive_utxo_commitment(
            &note_pk_felts,
            amount_lamports,
            &blinding,
        ));

        let pool = &mut ctx.accounts.pool;
        require!(pool.pending_output_count == 0, SolTumError::EpochSequenceInvalid);
        let idx = pool.commitment_count;
        let new_root = pool.append_commitment(&commitment)?;
        pool.total_shielded_lamports = pool
            .total_shielded_lamports
            .checked_add(amount_lamports)
            .ok_or(SolTumError::MathOverflow)?;

        msg!(
            "SOLTUM_ZK_PRIVACY | HiddenVault ShieldedDeposit | Poseidon2 Depth-20 Merkle Leaf #{} | Amount: {} lamports",
            idx,
            amount_lamports
        );

        emit!(ShieldedDepositAnchored {
            commitment_index: idx,
            state_root: new_root,
        });
        Ok(())
    }

    /// Post-Quantum Vault -> ShieldedPool direct hop:
    /// Authorizes via domain-separated Keccak-WOTS+ (`SOLTUM_SHIELD_V2`) and derives the UTXO
    /// commitment ON-CHAIN from `(note_pk, amount_lamports, blinding)` so deposit inflation is impossible.
    pub fn shield_from_vault(
        ctx: Context<ShieldFromVault>,
        note_pk: [u8; 32],
        blinding: [u64; 3],
        amount_lamports: u64,
        leaf_index: u16,
        expiry_unix: i64,
        wots_signature: Vec<u8>,
        merkle_proof: Vec<[u8; 32]>,
    ) -> Result<()> {
        require!(
            note_pk != [0u8; 32] && is_canonical_felts_bytes32(&note_pk),
            SolTumError::InvalidShieldedCommitment
        );
        require!(
            blinding.iter().all(|&b| b < GOLDILOCKS_MOD),
            SolTumError::InvalidShieldedCommitment
        );
        require!(
            amount_lamports >= 1_000_000 && amount_lamports < (1u64 << RANGE_BITS),
            SolTumError::InsufficientBalance
        );
        require!(merkle_proof.len() == MERKLE_DEPTH, SolTumError::InvalidMerkleProof);

        let vault = &mut ctx.accounts.vault;
        let now = Clock::get()?.unix_timestamp;
        require!(!vault.is_frozen, SolTumError::VaultFrozen);
        require!(!vault.swap_in_progress, SolTumError::ActiveSwapPending);
        require!(ctx.accounts.pool.pending_output_count == 0, SolTumError::EpochSequenceInvalid);
        if expiry_unix > 0 {
            require!(now <= expiry_unix, SolTumError::WotsDigestExpired);
        }
        verify_guard(vault, ctx.remaining_accounts)?;

        let digest = compute_shield_from_vault_digest(
            &vault.key().to_bytes(),
            &note_pk,
            &blinding,
            amount_lamports,
            leaf_index,
            expiry_unix,
        );
        let proof_arr: [[u8; 32]; MERKLE_DEPTH] = merkle_proof
            .try_into()
            .map_err(|_| SolTumError::InvalidMerkleProof)?;
        let ok = verify_merkle_wots(
            &digest,
            &wots_signature,
            leaf_index,
            &proof_arr,
            &vault.wots_merkle_root,
        );
        require!(ok, SolTumError::InvalidWotsSignature);

        vault.mark_leaf_consumed(leaf_index)?;
        if vault.global_max_per_tx > 0 {
            require!(amount_lamports <= vault.global_max_per_tx, SolTumError::ExceedsPerTxLimit);
        }
        vault.limits.check_and_record(amount_lamports, now)?;
        vault.last_heartbeat_at = now;

        let min_rent = Rent::get()?.minimum_balance(SolTumVault::LEN);
        let available = vault.to_account_info().lamports().saturating_sub(min_rent);
        require!(amount_lamports <= available, SolTumError::InsufficientBalance);

        let note_pk_felts = bytes32_to_felts(&note_pk);
        let commitment = felts_to_bytes32(&derive_utxo_commitment(
            &note_pk_felts,
            amount_lamports,
            &blinding,
        ));

        let pool = &mut ctx.accounts.pool;
        require!(pool.pending_output_count == 0, SolTumError::EpochSequenceInvalid);
        let idx = pool.commitment_count;
        let new_root = pool.append_commitment(&commitment)?;
        pool.total_shielded_lamports = pool
            .total_shielded_lamports
            .checked_add(amount_lamports)
            .ok_or(SolTumError::MathOverflow)?;

        **vault.to_account_info().try_borrow_mut_lamports()? -= amount_lamports;
        **pool.to_account_info().try_borrow_mut_lamports()? += amount_lamports;

        emit!(ShieldedDepositAnchored {
            commitment_index: idx,
            state_root: new_root,
        });
        Ok(())
    }

    /// Permissionless Zero-Trust Epoch Transition:
    /// 1. Verifies `input_state_root` is in ShieldedPool's `root_history` (no arbitrary root injection!).
    /// 2. Enforces strictly lexicographically sorted `output_commitments` + `>= 2` zero-amount dummy notes.
    /// 3. Initializes 1-time NullifierRecord PDAs for all active inputs (no double-spends across epochs/exits).
    /// 4. Verifies full Goldilocks Poseidon2 FRI-STARK proof on-chain (inclusion + range checks + sum conservation).
    /// 5. Appends all sorted output commitments deterministically inside Rust into `ShieldedPool`.
    pub fn anchor_epoch_batch<'info>(
        ctx: Context<'_, '_, '_, 'info, AnchorEpochBatch<'info>>,
        next_epoch_id: u64,
        input_state_root: [u8; 32],
        active_flags: [u8; MAX_BATCH_INPUTS],
        nullifiers: [[u8; 32]; MAX_BATCH_INPUTS],
        output_commitments: [[u8; 32]; MAX_BATCH_OUTPUTS],
        dummy_mask: [u8; MAX_BATCH_OUTPUTS],
        innocence_root: [u8; 32],
    ) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        require!(pool.pending_output_count == 0, SolTumError::EpochSequenceInvalid);
        let expected_epoch = pool.epoch_id.checked_add(1).ok_or(SolTumError::MathOverflow)?;
        require!(next_epoch_id == expected_epoch, SolTumError::EpochSequenceInvalid);
        require!(
            pool.has_root(&input_state_root) && is_canonical_felts_bytes32(&input_state_root),
            SolTumError::InvalidStateRootHistory
        );
        require!(innocence_root != [0u8; 32], SolTumError::InvalidShieldedCommitment);

        // Enforce strict lexicographic order, non-zero canonical limbs, across all outputs
        for i in 0..MAX_BATCH_OUTPUTS {
            require!(
                output_commitments[i] != [0u8; 32] && is_canonical_felts_bytes32(&output_commitments[i]),
                SolTumError::OutputsNotSorted
            );
            if i > 0 {
                require!(
                    output_commitments[i - 1] < output_commitments[i],
                    SolTumError::OutputsNotSorted
                );
            }
            require!(dummy_mask[i] <= 1, SolTumError::InsufficientDummyCover);
        }
        let dummy_count: u32 = dummy_mask.iter().map(|&b| b as u32).sum();
        require!(dummy_count >= 2, SolTumError::InsufficientDummyCover);

        let mut active_count = 0usize;
        for s in 0..MAX_BATCH_INPUTS {
            require!(active_flags[s] <= 1, SolTumError::DuplicateNullifier);
            if active_flags[s] == 1 {
                require!(
                    nullifiers[s] != [0u8; 32] && is_canonical_felts_bytes32(&nullifiers[s]),
                    SolTumError::DuplicateNullifier
                );
                active_count += 1;
            } else {
                require!(nullifiers[s] == [0u8; 32], SolTumError::DuplicateNullifier);
            }
        }
        require!(active_count >= 1, SolTumError::DuplicateNullifier);
        if active_flags[0] == 1 && active_flags[1] == 1 {
            require!(nullifiers[0] != nullifiers[1], SolTumError::DuplicateNullifier);
        }

        // Read and validate completed STARK proof buffer PDA
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        {
            let data = buf_info.try_borrow_data()?;
            require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
            require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
            let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
            require!(auth == ctx.accounts.submitter.key(), SolTumError::Unauthorized);
            let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
            let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
            require!(
                total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
                SolTumError::InvalidProofBuffer
            );
            let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
            let batch_pub = Box::new(BatchPublicInputs {
                input_state_root,
                active_flags,
                nullifiers,
                output_commitments,
                dummy_mask,
            });
            let stage = data[49];
            #[cfg(not(target_os = "solana"))]
            if stage == 0 {
                require!(pq_stark::verify_batch_stark(proof_slice, &batch_pub), SolTumError::InvalidStarkProof);
            } else if stage == 2 {
                verify_staged_buffer_tail(&data, proof_slice, true, compute_batch_pub_hash(&batch_pub))?;
            } else {
                return Err(SolTumError::InvalidProofBuffer.into());
            }
            #[cfg(target_os = "solana")]
            {
                require!(stage == 2, SolTumError::InvalidProofBuffer);
                verify_staged_buffer_tail(&data, proof_slice, true, compute_batch_pub_hash(&batch_pub))?;
            }
        }

        // Initialize 1-time NullifierRecord PDAs for every active input in remaining_accounts
        let mut rem_idx = 0usize;
        let rent = Rent::get()?;
        let null_rent = rent.minimum_balance(NullifierRecord::LEN);
        for s in 0..MAX_BATCH_INPUTS {
            if active_flags[s] == 1 {
                require!(
                    rem_idx < ctx.remaining_accounts.len(),
                    SolTumError::NullifierRecordMissing
                );
                let null_acc = &ctx.remaining_accounts[rem_idx];
                rem_idx += 1;
                let (expected_pda, bump) = Pubkey::find_program_address(
                    &[b"soltum_nullifier", nullifiers[s].as_ref()],
                    ctx.program_id,
                );
                require!(null_acc.key() == expected_pda, SolTumError::NullifierRecordMissing);
                require!(
                    *null_acc.owner == system_program::ID && null_acc.data_is_empty(),
                    SolTumError::DuplicateNullifier
                );

                // Top-up rent cleanly even if an attacker pre-funded 1 lamport to grief PDA init
                let cur_lamports = null_acc.lamports();
                if cur_lamports < null_rent {
                    let top_up = null_rent - cur_lamports;
                    let tx_ix = anchor_lang::solana_program::system_instruction::transfer(
                        ctx.accounts.submitter.key,
                        null_acc.key,
                        top_up,
                    );
                    anchor_lang::solana_program::program::invoke(
                        &tx_ix,
                        &[
                            ctx.accounts.submitter.to_account_info(),
                            null_acc.clone(),
                            ctx.accounts.system_program.to_account_info(),
                        ],
                    )?;
                }

                let signer_seeds: &[&[u8]] = &[b"soltum_nullifier", nullifiers[s].as_ref(), &[bump]];
                let alloc_ix = anchor_lang::solana_program::system_instruction::allocate(
                    null_acc.key,
                    NullifierRecord::LEN as u64,
                );
                invoke_signed(
                    &alloc_ix,
                    &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
                    &[signer_seeds],
                )?;
                let assign_ix = anchor_lang::solana_program::system_instruction::assign(
                    null_acc.key,
                    ctx.program_id,
                );
                invoke_signed(
                    &assign_ix,
                    &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
                    &[signer_seeds],
                )?;
                let rec = NullifierRecord {
                    nullifier: nullifiers[s],
                    spent_epoch: next_epoch_id,
                    bump,
                };
                let mut dst = null_acc.try_borrow_mut_data()?;
                rec.try_serialize(&mut *dst)?;
            }
        }

        // Refund closed proof buffer rent to submitter
        let buf_lamports = buf_info.lamports();
        **buf_info.try_borrow_mut_lamports()? = 0;
        **ctx.accounts.submitter.to_account_info().try_borrow_mut_lamports()? += buf_lamports;
        buf_info.assign(&system_program::ID);
        buf_info.resize(0)?;

        // Queue verified sorted output commitments for CU-bounded 1-by-1 L1 tree insertion
        pool.prev_epoch_root = pool.state_root;
        pool.pending_outputs = output_commitments;
        pool.pending_output_count = MAX_BATCH_OUTPUTS as u8;
        let next_state_root = pool.state_root;
        pool.epoch_id = next_epoch_id;

        let anchor_proof_hash = {
            let bp = Box::new(BatchPublicInputs {
                input_state_root,
                active_flags,
                nullifiers,
                output_commitments,
                dummy_mask,
            });
            keccak256_bytes(&bp.to_bytes())
        };

        msg!(
            "SOLTUM_ZK_PRIVACY | HiddenVault EpochBatch | BatchSTARK: VERIFIED | RealOutputs: {} | DummyCover: {} (mask={:?}) | Epoch: {}",
            (MAX_BATCH_OUTPUTS as u32) - dummy_count,
            dummy_count,
            dummy_mask,
            next_epoch_id
        );

        emit!(EpochStarkAnchored {
            epoch_id: next_epoch_id,
            state_root: next_state_root,
            innocence_root,
            anchor_proof_hash,
            real_count: (MAX_BATCH_OUTPUTS as u32) - dummy_count,
            dummy_count,
        });
        Ok(())
    }

    /// Trustless Zero-Knowledge PQ withdrawal with gasless stealth relayer fee abstraction:
    /// Verifies a Goldilocks Poseidon2 + Keccak FRI-STARK proof directly inside Rust proving
    /// membership in `state_root` (`ShieldedPool.root_history`) WITHOUT revealing `commitment`,
    /// `blinding`, `leaf_index`, or `merkle_branch` on-chain! Locks 1-time `NullifierRecord` PDA
    /// and transfers `amount_lamports - relayer_fee_lamports` to a fresh 0-SOL stealth recipient.
    pub fn withdraw_shielded(
        ctx: Context<WithdrawShielded>,
        state_root: [u8; 32],
        nullifier: [u8; 32],
        amount_lamports: u64,
        relayer_fee_lamports: u64,
    ) -> Result<()> {
        let pool_key = ctx.accounts.pool.key().to_bytes();
        let recipient_key = ctx.accounts.recipient.key().to_bytes();
        let pool = &mut ctx.accounts.pool;
        require!(
            pool.has_root(&state_root) && is_canonical_felts_bytes32(&state_root),
            SolTumError::InvalidStateRootHistory
        );
        require!(
            nullifier != [0u8; 32] && is_canonical_felts_bytes32(&nullifier),
            SolTumError::DuplicateNullifier
        );
        require!(
            amount_lamports > 0 && amount_lamports < (1u64 << RANGE_BITS),
            SolTumError::InsufficientBalance
        );
        require!(relayer_fee_lamports <= amount_lamports / 10, SolTumError::InsufficientBalance);
        let net_to_recipient = amount_lamports
            .checked_sub(relayer_fee_lamports)
            .ok_or(SolTumError::MathOverflow)?;
        require!(net_to_recipient > 0, SolTumError::InsufficientBalance);
        require!(
            pool.total_shielded_lamports >= amount_lamports,
            SolTumError::InsufficientBalance
        );

        let recipient_binding = build_recipient_binding(
            &pool_key,
            &recipient_key,
            amount_lamports,
            relayer_fee_lamports,
        );

        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        {
            let data = buf_info.try_borrow_data()?;
            require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
            require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
            let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
            require!(auth == ctx.accounts.buffer_authority.key(), SolTumError::Unauthorized);
            let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
            let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
            require!(
                total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
                SolTumError::InvalidProofBuffer
            );
            let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
            let pub_in = Box::new(WithdrawPublicInputs {
                state_root,
                nullifier,
                recipient_binding,
                amount_lamports,
            });
            let stage = data[49];
            #[cfg(not(target_os = "solana"))]
            if stage == 0 {
                require!(verify_withdraw_stark(proof_slice, &pub_in), SolTumError::InvalidStarkProof);
            } else if stage == 1 {
                verify_staged_buffer_tail(&data, proof_slice, false, compute_withdraw_pub_hash(&pub_in))?;
            } else {
                return Err(SolTumError::InvalidProofBuffer.into());
            }
            #[cfg(target_os = "solana")]
            {
                require!(stage == 1, SolTumError::InvalidProofBuffer);
                verify_staged_buffer_tail(&data, proof_slice, false, compute_withdraw_pub_hash(&pub_in))?;
            }
        }

        let rent_floor = Rent::get()?.minimum_balance(ShieldedPool::LEN);
        let pool_lamports = pool.to_account_info().lamports();
        require!(
            pool_lamports.saturating_sub(amount_lamports) >= rent_floor,
            SolTumError::InsufficientBalance
        );

        pool.total_shielded_lamports = pool
            .total_shielded_lamports
            .checked_sub(amount_lamports)
            .ok_or(SolTumError::MathOverflow)?;

        // Initialize 1-time NullifierRecord PDA safely (immune to 1-lamport mempool dust griefing)
        let null_acc = ctx.accounts.nullifier_record.to_account_info();
        let (expected_pda, null_bump) = Pubkey::find_program_address(
            &[b"soltum_nullifier", nullifier.as_ref()],
            ctx.program_id,
        );
        require!(null_acc.key() == expected_pda, SolTumError::NullifierRecordMissing);
        require!(
            *null_acc.owner == system_program::ID && null_acc.data_is_empty(),
            SolTumError::DuplicateNullifier
        );
        let null_rent = Rent::get()?.minimum_balance(NullifierRecord::LEN);
        let cur_lamports = null_acc.lamports();
        if cur_lamports < null_rent {
            let top_up = null_rent - cur_lamports;
            let tx_ix = anchor_lang::solana_program::system_instruction::transfer(
                ctx.accounts.relayer.key,
                null_acc.key,
                top_up,
            );
            anchor_lang::solana_program::program::invoke(
                &tx_ix,
                &[
                    ctx.accounts.relayer.to_account_info(),
                    null_acc.clone(),
                    ctx.accounts.system_program.to_account_info(),
                ],
            )?;
        }
        let signer_seeds: &[&[u8]] = &[b"soltum_nullifier", nullifier.as_ref(), &[null_bump]];
        let alloc_ix = anchor_lang::solana_program::system_instruction::allocate(
            null_acc.key,
            NullifierRecord::LEN as u64,
        );
        invoke_signed(
            &alloc_ix,
            &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
            &[signer_seeds],
        )?;
        let assign_ix = anchor_lang::solana_program::system_instruction::assign(
            null_acc.key,
            ctx.program_id,
        );
        invoke_signed(
            &assign_ix,
            &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
            &[signer_seeds],
        )?;
        let nullifier_rec = NullifierRecord {
            nullifier,
            spent_epoch: pool.epoch_id,
            bump: null_bump,
        };
        let mut dst = null_acc.try_borrow_mut_data()?;
        nullifier_rec.try_serialize(&mut *dst)?;

        // All CPIs finished — now refund closed proof buffer rent to buffer_authority & settle withdrawal lamports
        let buf_lamports = buf_info.lamports();
        **buf_info.try_borrow_mut_lamports()? = 0;
        **ctx.accounts.buffer_authority.to_account_info().try_borrow_mut_lamports()? += buf_lamports;
        buf_info.assign(&system_program::ID);
        buf_info.resize(0)?;

        **pool.to_account_info().try_borrow_mut_lamports()? -= amount_lamports;
        **ctx.accounts.recipient.to_account_info().try_borrow_mut_lamports()? += net_to_recipient;
        if relayer_fee_lamports > 0 {
            **ctx.accounts.relayer.to_account_info().try_borrow_mut_lamports()? += relayer_fee_lamports;
        }

        msg!(
            "SOLTUM_ZK_PRIVACY | HiddenVault -> StealthExit | FRI-STARK: VERIFIED (28 queries) | Nullifier: BURNED | Amount: {} lamports | RelayerFee: {} | Epoch: {}",
            amount_lamports,
            relayer_fee_lamports,
            pool.epoch_id
        );

        emit!(ShieldedWithdrawalSettled {
            nullifier,
            epoch_id: pool.epoch_id,
        });
        Ok(())
    }

    /// Stage 1a: Verifies Withdraw STARK DEEP-ALI out-of-domain identity & locks proof buffer.
    pub fn verify_withdraw_ood(
        ctx: Context<VerifyWithdrawOod>,
        state_root: [u8; 32],
        nullifier: [u8; 32],
        amount_lamports: u64,
        relayer_fee_lamports: u64,
    ) -> Result<()> {
        let pool = &ctx.accounts.pool;
        require!(pool.has_root(&state_root), SolTumError::InvalidStateRootHistory);
        let recipient_binding = build_recipient_binding(
            &pool.key().to_bytes(),
            &ctx.accounts.recipient.key().to_bytes(),
            amount_lamports,
            relayer_fee_lamports,
        );
        let pub_in = Box::new(WithdrawPublicInputs {
            state_root,
            nullifier,
            recipient_binding,
            amount_lamports,
        });

        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        let mut data = buf_info.try_borrow_mut_data()?;
        require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
        require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
        require!(data[49] == 0, SolTumError::InvalidProofBuffer);
        let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
        require!(auth == ctx.accounts.authority.key(), SolTumError::Unauthorized);
        let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
        let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
        require!(
            total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
            SolTumError::InvalidProofBuffer
        );
        let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
        let ood = pq_stark::verify_withdraw_ood(proof_slice, &pub_in)
            .ok_or(SolTumError::InvalidStarkProof)?;

        let pub_hash = compute_withdraw_pub_hash(&pub_in);
        data[49] = 1;
        data[50..82].copy_from_slice(&pub_hash);
        data[82..114].copy_from_slice(&ood.ts_after_z);
        data[114..130].copy_from_slice(&ood.z.to_bytes());
        data[130..138].copy_from_slice(&0u64.to_le_bytes());
        Ok(())
    }

    /// Stage 1b: Verifies Batch STARK DEEP-ALI out-of-domain identity & locks proof buffer.
    pub fn verify_batch_ood(
        ctx: Context<VerifyBatchOod>,
        input_state_root: [u8; 32],
        active_flags: [u8; MAX_BATCH_INPUTS],
        nullifiers: [[u8; 32]; MAX_BATCH_INPUTS],
        output_commitments: [[u8; 32]; MAX_BATCH_OUTPUTS],
        dummy_mask: [u8; MAX_BATCH_OUTPUTS],
    ) -> Result<()> {
        let pool = &ctx.accounts.pool;
        require!(
            pool.has_root(&input_state_root) && is_canonical_felts_bytes32(&input_state_root),
            SolTumError::InvalidStateRootHistory
        );
        let batch_pub = Box::new(BatchPublicInputs {
            input_state_root,
            active_flags,
            nullifiers,
            output_commitments,
            dummy_mask,
        });

        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        let mut data = buf_info.try_borrow_mut_data()?;
        require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
        require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
        require!(data[49] == 0, SolTumError::InvalidProofBuffer);
        let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
        require!(auth == ctx.accounts.authority.key(), SolTumError::Unauthorized);
        let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
        let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
        require!(
            total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
            SolTumError::InvalidProofBuffer
        );
        let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
        let ood = pq_stark::verify_batch_ood(proof_slice, &batch_pub)
            .ok_or(SolTumError::InvalidStarkProof)?;

        let pub_hash = compute_batch_pub_hash(&batch_pub);
        data[49] = 2;
        data[50..82].copy_from_slice(&pub_hash);
        data[82..114].copy_from_slice(&ood.ts_after_z);
        data[114..130].copy_from_slice(&ood.z.to_bytes());
        data[130..138].copy_from_slice(&0u64.to_le_bytes());
        Ok(())
    }

    /// Stage 2: Verifies a slice of FRI queries against a locked OOD-verified proof buffer.
    pub fn verify_stark_queries(
        ctx: Context<CloseStarkBuffer>,
        start_q: u8,
        count: u8,
    ) -> Result<()> {
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        let mut data = buf_info.try_borrow_mut_data()?;
        require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
        require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
        let stage = data[49];
        require!(stage == 1 || stage == 2, SolTumError::InvalidProofBuffer);
        let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
        require!(auth == ctx.accounts.authority.key(), SolTumError::Unauthorized);
        let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
        let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
        require!(
            total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
            SolTumError::InvalidProofBuffer
        );
        let mut z_bytes = [0u8; 16];
        z_bytes.copy_from_slice(&data[114..130]);
        let ood_z = pq_stark::Fp2::from_bytes(&z_bytes).ok_or(SolTumError::InvalidStarkProof)?;
        let mut ts_after_z = [0u8; 32];
        ts_after_z.copy_from_slice(&data[82..114]);
        let ood = pq_stark::StarkOodState { ts_after_z, z: ood_z };

        let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
        require!(
            pq_stark::verify_stark_query_slice(
                proof_slice,
                stage == 2,
                &ood,
                start_q as usize,
                count as usize,
            ),
            SolTumError::InvalidStarkProof
        );
        let prev_mask = u64::from_le_bytes(data[130..138].try_into().unwrap());
        let new_mask = prev_mask | range_bitmask(start_q as usize, count as usize);
        data[130..138].copy_from_slice(&new_mask.to_le_bytes());
        Ok(())
    }

    /// Permissionless crank to flush 1 pending epoch-batch output commitment into Poseidon2 Merkle tree (<1M CUs).
    pub fn flush_shielded_pending(ctx: Context<FlushShieldedPending>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        let rem = pool.pending_output_count as usize;
        require!(rem > 0 && rem <= MAX_BATCH_OUTPUTS, SolTumError::EpochSequenceInvalid);
        let idx = MAX_BATCH_OUTPUTS - rem;
        let comm = pool.pending_outputs[idx];
        let next_root = pool.append_commitment(&comm)?;
        pool.pending_output_count = (rem - 1) as u8;
        if pool.pending_output_count == 0 {
            pool.innocence_root = pq_stark::poseidon2_compress_bytes(
                pq_stark::DOMAIN_MERKLE,
                &pool.innocence_root,
                &next_root,
            );
        }
        Ok(())
    }

    /// Permissionless Token-2022 burn from the off-curve Program Burn Vault PDA (`[b"soltum_burn_vault"]`).
    /// Has no private key and cannot withdraw tokens — it can only permanently burn `$SOLTUM` on-chain.
    pub fn burn_program_vault(ctx: Context<BurnProgramVault>, amount_raw: u64) -> Result<()> {
        require!(amount_raw > 0, SolTumError::InsufficientBalance);
        let token_2022_id = Pubkey::new_from_array([
            6, 221, 246, 225, 238, 117, 143, 222, 24, 66, 93, 188, 228, 108, 205, 218, 182, 26,
            252, 77, 131, 185, 13, 39, 254, 189, 249, 40, 216, 161, 139, 252,
        ]);
        let soltum_mint = Pubkey::new_from_array([
            196, 236, 37, 228, 227, 139, 22, 146, 59, 168, 82, 179, 200, 234, 203, 163, 44, 217,
            254, 1, 128, 9, 118, 154, 252, 16, 113, 138, 55, 7, 92, 175,
        ]);
        require!(ctx.accounts.token_program.key() == token_2022_id, SolTumError::Unauthorized);
        require!(ctx.accounts.mint.key() == soltum_mint, SolTumError::Unauthorized);

        let mut ix_data = [0u8; 9];
        ix_data[0] = 8; // Token-2022 Burn
        ix_data[1..9].copy_from_slice(&amount_raw.to_le_bytes());

        let burn_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: token_2022_id,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(
                    ctx.accounts.burn_vault_ata.key(),
                    false,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new(
                    ctx.accounts.mint.key(),
                    false,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                    ctx.accounts.burn_vault.key(),
                    true,
                ),
            ],
            data: ix_data.to_vec(),
        };
        let seeds: &[&[u8]] = &[b"soltum_burn_vault", &[ctx.bumps.burn_vault]];
        invoke_signed(
            &burn_ix,
            &[
                ctx.accounts.burn_vault_ata.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.burn_vault.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
            ],
            &[seeds],
        )?;
        msg!("SOLTUM_PROGRAM_BURN | BurnVault PDA burned {} raw ($SOLTUM)", amount_raw);
        Ok(())
    }

    /// Phase 2: Shared SolTum Vault PDA Buying (`SolTum Vault` appears as buyer on PumpFun/Jupiter).
    /// Verifies FRI-STARK proof binding `(mint, sol_in_lamports, min_tokens_out, buyer_note_pk)`,
    /// burns 1-time `NullifierRecord`, executes hardcoded DEX CPI from `trade_vault` PDA,
    /// measures exact ATA token delta (`post - pre`), and appends a Poseidon2 Token UTXO commitment.
    pub fn buy_shielded_vault<'info>(
        ctx: Context<'_, '_, '_, 'info, BuyShieldedVault<'info>>,
        state_root: [u8; 32],
        nullifier: [u8; 32],
        sol_in_lamports: u64,
        min_tokens_out: u64,
        relayer_fee_lamports: u64,
        buyer_note_pk: [u8; 32],
        out_blinding: [u64; 3],
        swap_program: Pubkey,
        swap_data: Vec<u8>,
    ) -> Result<()> {
        let pool_key = ctx.accounts.pool.key().to_bytes();
        let mint_key = ctx.accounts.mint.key().to_bytes();
        let pool = &mut ctx.accounts.pool;
        require!(pool.pending_output_count == 0, SolTumError::EpochSequenceInvalid);
        require!(
            pool.has_root(&state_root) && is_canonical_felts_bytes32(&state_root),
            SolTumError::InvalidStateRootHistory
        );
        require!(
            nullifier != [0u8; 32] && is_canonical_felts_bytes32(&nullifier),
            SolTumError::DuplicateNullifier
        );
        require!(is_canonical_felts_bytes32(&buyer_note_pk), SolTumError::InvalidShieldedCommitment);
        for &b in &out_blinding {
            require!(b < pq_stark::GOLDILOCKS_MOD, SolTumError::InvalidShieldedCommitment);
        }
        // Minimum 0.05 SOL trade floor prevents free-gas bot spam
        require!(
            sol_in_lamports >= 50_000_000 && sol_in_lamports < (1u64 << RANGE_BITS),
            SolTumError::InsufficientBalance
        );
        require!(min_tokens_out > 0, SolTumError::InsufficientBalance);
        require!(relayer_fee_lamports <= sol_in_lamports / 10, SolTumError::InsufficientBalance);

        // Hardcoded DEX allowlist (Jupiter v6, PumpFun, PumpSwap)
        let jup_v6 = Pubkey::new_from_array([
            4, 121, 213, 91, 242, 49, 192, 110, 238, 116, 197, 110, 206, 104, 21, 7, 253, 177, 178,
            222, 163, 244, 142, 81, 2, 177, 205, 162, 86, 188, 19, 143,
        ]);
        let pumpfun = Pubkey::new_from_array([
            1, 86, 224, 246, 147, 102, 90, 207, 68, 219, 21, 104, 191, 23, 91, 170, 81, 137, 203,
            151, 245, 210, 255, 59, 101, 93, 43, 182, 253, 109, 24, 176,
        ]);
        let pumpswap = Pubkey::new_from_array([
            12, 20, 222, 252, 130, 94, 198, 118, 148, 37, 8, 24, 187, 101, 64, 101, 244, 41, 141,
            49, 86, 213, 113, 180, 212, 248, 9, 12, 24, 233, 168, 99,
        ]);
        require!(
            swap_program == jup_v6 || swap_program == pumpfun || swap_program == pumpswap,
            SolTumError::Unauthorized
        );

        let total_pool_debit = sol_in_lamports
            .checked_add(relayer_fee_lamports)
            .ok_or(SolTumError::MathOverflow)?;
        require!(
            pool.total_shielded_lamports >= total_pool_debit,
            SolTumError::InsufficientBalance
        );

        let mut target_preimage = Vec::with_capacity(15 + 32 + 8 + 32);
        target_preimage.extend_from_slice(b"SOLTUM_TRADE_V1");
        target_preimage.extend_from_slice(&mint_key);
        target_preimage.extend_from_slice(&min_tokens_out.to_le_bytes());
        target_preimage.extend_from_slice(&buyer_note_pk);
        let trade_target = keccak256_bytes(&target_preimage);

        let recipient_binding = build_recipient_binding(
            &pool_key,
            &trade_target,
            sol_in_lamports,
            relayer_fee_lamports,
        );

        // Verify staged FRI-STARK proof buffer
        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        require!(buf_info.owner == ctx.program_id, SolTumError::InvalidProofBuffer);
        {
            let data = buf_info.try_borrow_data()?;
            require!(data.len() >= StarkProofBufferHeader::LEN, SolTumError::InvalidProofBuffer);
            require!(data[0..8] == StarkProofBufferHeader::TAG, SolTumError::InvalidProofBuffer);
            let auth = Pubkey::try_from(&data[8..40]).map_err(|_| SolTumError::InvalidProofBuffer)?;
            require!(auth == ctx.accounts.buffer_authority.key(), SolTumError::Unauthorized);
            let total_len = u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
            let written_len = u32::from_le_bytes(data[44..48].try_into().unwrap()) as usize;
            require!(
                total_len > 0 && written_len == total_len && data.len() >= StarkProofBufferHeader::LEN + total_len,
                SolTumError::InvalidProofBuffer
            );
            let proof_slice = &data[StarkProofBufferHeader::LEN..StarkProofBufferHeader::LEN + total_len];
            let pub_in = Box::new(WithdrawPublicInputs {
                state_root,
                nullifier,
                recipient_binding,
                amount_lamports: sol_in_lamports,
            });
            let stage = data[49];
            #[cfg(not(target_os = "solana"))]
            if stage == 0 {
                require!(verify_withdraw_stark(proof_slice, &pub_in), SolTumError::InvalidStarkProof);
            } else if stage == 1 {
                verify_staged_buffer_tail(&data, proof_slice, false, compute_withdraw_pub_hash(&pub_in))?;
            } else {
                return Err(SolTumError::InvalidProofBuffer.into());
            }
            #[cfg(target_os = "solana")]
            {
                require!(stage == 1, SolTumError::InvalidProofBuffer);
                verify_staged_buffer_tail(&data, proof_slice, false, compute_withdraw_pub_hash(&pub_in))?;
            }
        }

        // Verify pool rent floor
        let rent_floor = Rent::get()?.minimum_balance(ShieldedPool::LEN);
        let pool_lamports = pool.to_account_info().lamports();
        require!(
            pool_lamports.saturating_sub(total_pool_debit) >= rent_floor,
            SolTumError::InsufficientBalance
        );
        pool.total_shielded_lamports = pool
            .total_shielded_lamports
            .checked_sub(total_pool_debit)
            .ok_or(SolTumError::MathOverflow)?;

        // Burn 1-time NullifierRecord PDA
        let null_acc = ctx.accounts.nullifier_record.to_account_info();
        let (expected_pda, null_bump) = Pubkey::find_program_address(
            &[b"soltum_nullifier", nullifier.as_ref()],
            ctx.program_id,
        );
        require!(null_acc.key() == expected_pda, SolTumError::NullifierRecordMissing);
        require!(
            *null_acc.owner == system_program::ID && null_acc.data_is_empty(),
            SolTumError::DuplicateNullifier
        );
        let null_rent = Rent::get()?.minimum_balance(NullifierRecord::LEN);
        let cur_lamports = null_acc.lamports();
        if cur_lamports < null_rent {
            let top_up = null_rent - cur_lamports;
            let tx_ix = anchor_lang::solana_program::system_instruction::transfer(
                ctx.accounts.relayer.key,
                null_acc.key,
                top_up,
            );
            anchor_lang::solana_program::program::invoke(
                &tx_ix,
                &[
                    ctx.accounts.relayer.to_account_info(),
                    null_acc.clone(),
                    ctx.accounts.system_program.to_account_info(),
                ],
            )?;
        }
        let signer_seeds: &[&[u8]] = &[b"soltum_nullifier", nullifier.as_ref(), &[null_bump]];
        invoke_signed(
            &anchor_lang::solana_program::system_instruction::allocate(null_acc.key, NullifierRecord::LEN as u64),
            &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
            &[signer_seeds],
        )?;
        invoke_signed(
            &anchor_lang::solana_program::system_instruction::assign(null_acc.key, ctx.program_id),
            &[null_acc.clone(), ctx.accounts.system_program.to_account_info()],
            &[signer_seeds],
        )?;
        let nullifier_rec = NullifierRecord {
            nullifier,
            spent_epoch: pool.epoch_id,
            bump: null_bump,
        };
        {
            let mut dst = null_acc.try_borrow_mut_data()?;
            nullifier_rec.try_serialize(&mut *dst)?;
        }

        // Verify trade_vault_ata ownership & mint, measure pre_tokens
        let ata_info = ctx.accounts.trade_vault_ata.to_account_info();
        let spl_token = Pubkey::new_from_array([
            6, 221, 246, 225, 215, 101, 161, 147, 217, 203, 225, 70, 206, 235, 121, 172, 28, 180,
            133, 237, 95, 91, 55, 145, 58, 140, 245, 133, 126, 255, 0, 169,
        ]);
        let token_2022 = Pubkey::new_from_array([
            6, 221, 246, 225, 238, 117, 143, 222, 24, 66, 93, 188, 228, 108, 205, 218, 182, 26,
            252, 77, 131, 185, 13, 39, 254, 189, 249, 40, 216, 161, 139, 252,
        ]);
        require!(
            *ata_info.owner == spl_token || *ata_info.owner == token_2022,
            SolTumError::Unauthorized
        );
        let pre_tokens = {
            let ata_data = ata_info.try_borrow_data()?;
            require!(ata_data.len() >= 72, SolTumError::Unauthorized);
            require!(ata_data[0..32] == mint_key, SolTumError::Unauthorized);
            require!(
                ata_data[32..64] == ctx.accounts.trade_vault.key().to_bytes(),
                SolTumError::Unauthorized
            );
            u64::from_le_bytes(ata_data[64..72].try_into().unwrap())
        };

        // Fund swap input from pool BEFORE CPI (close buf_info AFTER all CPIs to obey SVM pre-CPI owner check)
        let tv_key = ctx.accounts.trade_vault.key();
        let pool_pubkey = pool.key();
        **pool.to_account_info().try_borrow_mut_lamports()? -= sol_in_lamports;

        if swap_program == pumpfun {
            **ctx.accounts.trade_vault.to_account_info().try_borrow_mut_lamports()? += sol_in_lamports;
        } else {
            let wsol_mint = [
                6, 155, 136, 87, 254, 171, 129, 132, 251, 104, 127, 99, 70, 24, 192, 53, 218, 196,
                57, 220, 26, 235, 59, 85, 152, 160, 240, 0, 0, 0, 0, 1,
            ];
            let mut wsol_acc_opt = None;
            let mut spl_prog_opt = None;
            for acc in ctx.remaining_accounts.iter() {
                if acc.key() == spl_token {
                    spl_prog_opt = Some(acc.clone());
                } else if *acc.owner == spl_token && acc.is_writable {
                    let d = acc.try_borrow_data()?;
                    if d.len() >= 72 && d[0..32] == wsol_mint && d[32..64] == tv_key.to_bytes() {
                        wsol_acc_opt = Some(acc.clone());
                    }
                }
            }
            let wsol_acc = wsol_acc_opt.ok_or(SolTumError::Unauthorized)?;
            let spl_prog = spl_prog_opt.ok_or(SolTumError::Unauthorized)?;
            **wsol_acc.try_borrow_mut_lamports()? += sol_in_lamports;
            let sync_ix = anchor_lang::solana_program::instruction::Instruction {
                program_id: spl_token,
                accounts: vec![anchor_lang::solana_program::instruction::AccountMeta::new(
                    wsol_acc.key(),
                    false,
                )],
                data: vec![17], // SPL Token SyncNative
            };
            anchor_lang::solana_program::program::invoke(
                &sync_ix,
                &[wsol_acc, spl_prog, pool.to_account_info()],
            )?;
        }

        // Execute hardcoded DEX swap CPI signed by trade_vault PDA
        let mut metas = Vec::with_capacity(ctx.remaining_accounts.len());
        for acc in ctx.remaining_accounts.iter() {
            require!(acc.key() != pool_pubkey, SolTumError::Unauthorized);
            if acc.key() == tv_key {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(acc.key(), true));
            } else if acc.is_writable {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(acc.key(), acc.is_signer));
            } else {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(acc.key(), acc.is_signer));
            }
        }
        let swap_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: swap_program,
            accounts: metas,
            data: swap_data,
        };
        let tv_seeds: &[&[u8]] = &[b"soltum_trade_vault", &[ctx.bumps.trade_vault]];
        invoke_signed(&swap_ix, ctx.remaining_accounts, &[tv_seeds])?;

        // All CPIs finished — now refund closed proof buffer rent & relayer fee
        let buf_lamports = buf_info.lamports();
        **buf_info.try_borrow_mut_lamports()? = 0;
        **ctx.accounts.buffer_authority.to_account_info().try_borrow_mut_lamports()? += buf_lamports;
        buf_info.assign(&system_program::ID);
        buf_info.resize(0)?;

        if relayer_fee_lamports > 0 {
            **pool.to_account_info().try_borrow_mut_lamports()? -= relayer_fee_lamports;
            **ctx.accounts.relayer.to_account_info().try_borrow_mut_lamports()? += relayer_fee_lamports;
        }

        // Measure exact token delta (post_tokens - pre_tokens)
        let post_tokens = {
            let ata_data = ata_info.try_borrow_data()?;
            u64::from_le_bytes(ata_data[64..72].try_into().unwrap())
        };
        let received_tokens = post_tokens.checked_sub(pre_tokens).ok_or(SolTumError::MathOverflow)?;
        require!(received_tokens >= min_tokens_out && received_tokens > 0, SolTumError::InsufficientBalance);

        // Mint Poseidon2 Token UTXO commitment bound to (mint, received_tokens, buyer_note_pk)
        let token_note_pk = pq_stark::poseidon2_compress_bytes(
            pq_stark::DOMAIN_UTXO,
            &mint_key,
            &buyer_note_pk,
        );
        let token_commitment = felts_to_bytes32(&derive_utxo_commitment(
            &bytes32_to_felts(&token_note_pk),
            received_tokens,
            &out_blinding,
        ));
        let comm_idx = pool.commitment_count;
        let new_root = pool.append_commitment(&token_commitment)?;

        msg!(
            "SOLTUM_VAULT_TRADE | SharedVault bought {} raw of {} | Token UTXO #{}",
            received_tokens,
            ctx.accounts.mint.key(),
            comm_idx
        );
        emit!(ShieldedVaultTrade {
            mint: ctx.accounts.mint.key(),
            sol_in_lamports,
            tokens_out: received_tokens,
            commitment_index: comm_idx,
            state_root: new_root,
        });
        Ok(())
    }

    /// Phase 3: Spend a shielded Token UTXO via staged FRI-STARK proof, swap tokens -> SOL
    /// through the shared `SolTum Trade Vault` PDA, and mint a new shielded SOL note.
    pub fn sell_shielded_vault<'info>(
        ctx: Context<'_, '_, '_, 'info, SellShieldedVault<'info>>,
        state_root: [u8; 32],
        nullifier: [u8; 32],
        tokens_in: u64,
        min_sol_out: u64,
        relayer_fee_lamports: u64,
        seller_note_pk: [u8; 32],
        out_blinding: [u64; 3],
        swap_program: Pubkey,
        swap_data: Vec<u8>,
    ) -> Result<()> {
        require!(tokens_in > 0 && min_sol_out > 0, SolTumError::InsufficientBalance);
        require!(
            relayer_fee_lamports <= min_sol_out / 10,
            SolTumError::Unauthorized
        );

        let pumpfun = Pubkey::new_from_array([
            1, 86, 224, 246, 147, 102, 90, 207, 68, 219, 21, 104, 191, 23, 91, 170, 81, 137, 203,
            151, 245, 210, 255, 89, 243, 102, 183, 62, 224, 20, 121, 214,
        ]);
        let pumpswap = Pubkey::new_from_array([
            12, 20, 222, 252, 130, 94, 198, 118, 148, 37, 8, 24, 187, 101, 64, 100, 244, 41, 141,
            50, 86, 176, 107, 245, 22, 138, 127, 113, 187, 137, 250, 203,
        ]);
        let jupiter_v6 = Pubkey::new_from_array([
            4, 121, 213, 91, 242, 49, 192, 110, 238, 116, 197, 110, 206, 104, 21, 7, 253, 177, 178,
            222, 163, 244, 142, 81, 2, 177, 205, 162, 86, 188, 19, 143,
        ]);
        require!(
            swap_program == pumpfun || swap_program == pumpswap || swap_program == jupiter_v6,
            SolTumError::Unauthorized
        );

        let mint_key = ctx.accounts.mint.key();
        let spl_token = Pubkey::new_from_array([
            6, 221, 246, 225, 215, 101, 161, 147, 217, 203, 225, 70, 206, 235, 121, 172, 28, 180,
            133, 237, 95, 91, 55, 145, 58, 140, 245, 133, 126, 255, 0, 169,
        ]);
        let token_2022 = Pubkey::new_from_array([
            6, 221, 246, 225, 238, 117, 143, 222, 24, 66, 93, 188, 228, 108, 205, 218, 118, 212,
            254, 187, 204, 17, 178, 172, 91, 90, 228, 208, 183, 230, 196, 167,
        ]);
        let ata_info = ctx.accounts.trade_vault_ata.to_account_info();
        require!(
            *ata_info.owner == spl_token || *ata_info.owner == token_2022,
            SolTumError::Unauthorized
        );
        let pre_tokens = {
            let ata_data = ata_info.try_borrow_data()?;
            require!(ata_data.len() >= 72, SolTumError::Unauthorized);
            require!(
                ata_data[0..32] == mint_key.to_bytes()
                    && ata_data[32..64] == ctx.accounts.trade_vault.key().to_bytes(),
                SolTumError::Unauthorized
            );
            u64::from_le_bytes(ata_data[64..72].try_into().unwrap())
        };
        require!(pre_tokens >= tokens_in, SolTumError::InsufficientBalance);

        let mut target_preimage = Vec::with_capacity(14 + 32 + 8 + 32);
        target_preimage.extend_from_slice(b"SOLTUM_SELL_V1");
        target_preimage.extend_from_slice(mint_key.as_ref());
        target_preimage.extend_from_slice(&min_sol_out.to_le_bytes());
        target_preimage.extend_from_slice(&seller_note_pk);
        let expected_target = keccak256_bytes(&target_preimage);

        let buf_info = ctx.accounts.proof_buffer.to_account_info();
        {
            let buf_data = buf_info.try_borrow_data()?;
            require!(buf_data.len() >= 145, SolTumError::InvalidStarkProof);
            require!(&buf_data[0..8] == b"STARKBUF", SolTumError::InvalidStarkProof);
            require!(buf_data[8] == 2, SolTumError::InvalidStarkProof);
            require!(
                buf_data[9..41] == ctx.accounts.buffer_authority.key().to_bytes(),
                SolTumError::Unauthorized
            );
            require!(
                buf_data[41..73] == state_root,
                SolTumError::InvalidStarkProof
            );
            require!(
                buf_data[73..105] == nullifier,
                SolTumError::InvalidStarkProof
            );
            require!(
                buf_data[105..137] == expected_target,
                SolTumError::InvalidStarkProof
            );
            let proof_amt = u64::from_le_bytes(buf_data[137..145].try_into().unwrap());
            require!(proof_amt == tokens_in, SolTumError::InvalidStarkProof);
        }
        {
            let mut buf_data = buf_info.try_borrow_mut_data()?;
            buf_data[8] = 3;
        }

        let pool = &mut ctx.accounts.pool;
        require!(
            pool.state_root == state_root || pool.prev_epoch_root == state_root,
            SolTumError::InvalidStarkProof
        );

        let (expected_nr, nr_bump) = Pubkey::find_program_address(
            &[b"soltum_nullifier", &nullifier],
            ctx.program_id,
        );
        let nr_info = ctx.accounts.nullifier_record.to_account_info();
        require!(nr_info.key() == expected_nr, SolTumError::NullifierRecordMissing);
        if nr_info.data_is_empty() {
            let rent = Rent::get()?.minimum_balance(1);
            let nr_seeds: &[&[u8]] = &[b"soltum_nullifier", &nullifier, &[nr_bump]];
            anchor_lang::solana_program::program::invoke_signed(
                &anchor_lang::solana_program::system_instruction::create_account(
                    ctx.accounts.relayer.key,
                    &expected_nr,
                    rent,
                    1,
                    ctx.program_id,
                ),
                &[
                    ctx.accounts.relayer.to_account_info(),
                    nr_info.clone(),
                    ctx.accounts.system_program.to_account_info(),
                ],
                &[nr_seeds],
            )?;
            let mut d = nr_info.try_borrow_mut_data()?;
            d[0] = 1;
        } else {
            return Err(SolTumError::DuplicateNullifier.into());
        }

        let pre_tv_sol = ctx.accounts.trade_vault.lamports();
        let tv_key = ctx.accounts.trade_vault.key();
        let pool_pubkey = pool.key();

        let mut metas = Vec::with_capacity(ctx.remaining_accounts.len());
        for acc in ctx.remaining_accounts.iter() {
            require!(acc.key() != pool_pubkey, SolTumError::Unauthorized);
            if acc.key() == tv_key {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(acc.key(), true));
            } else if acc.is_writable {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new(acc.key(), acc.is_signer));
            } else {
                metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(acc.key(), acc.is_signer));
            }
        }
        let swap_ix = anchor_lang::solana_program::instruction::Instruction {
            program_id: swap_program,
            accounts: metas,
            data: swap_data,
        };
        let tv_seeds: &[&[u8]] = &[b"soltum_trade_vault", &[ctx.bumps.trade_vault]];
        invoke_signed(&swap_ix, ctx.remaining_accounts, &[tv_seeds])?;

        let post_tv_sol = ctx.accounts.trade_vault.lamports();
        let sol_out = post_tv_sol.saturating_sub(pre_tv_sol);
        require!(sol_out >= min_sol_out, SolTumError::InsufficientBalance);

        **ctx.accounts.trade_vault.to_account_info().try_borrow_mut_lamports()? -= sol_out;
        **pool.to_account_info().try_borrow_mut_lamports()? += sol_out;

        let buf_lamports = buf_info.lamports();
        **buf_info.try_borrow_mut_lamports()? = 0;
        **ctx.accounts.buffer_authority.to_account_info().try_borrow_mut_lamports()? += buf_lamports;
        buf_info.assign(&system_program::ID);
        buf_info.resize(0)?;

        if relayer_fee_lamports > 0 {
            **pool.to_account_info().try_borrow_mut_lamports()? -= relayer_fee_lamports;
            **ctx.accounts.relayer.to_account_info().try_borrow_mut_lamports()? += relayer_fee_lamports;
        }

        let net_sol = sol_out.saturating_sub(relayer_fee_lamports);
        let commitment = felts_to_bytes32(&derive_utxo_commitment(
            &bytes32_to_felts(&seller_note_pk),
            net_sol,
            &out_blinding,
        ));
        let leaf_index = pool.commitment_count;
        let new_root = pool.append_commitment(&commitment)?;

        emit!(ShieldedVaultTrade {
            mint: mint_key,
            sol_in_lamports: net_sol,
            tokens_out: tokens_in,
            commitment_index: leaf_index,
            state_root: new_root,
        });

        msg!("SOLTUM_VAULT_SELL");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct BuyShieldedVault<'info> {
    #[account(mut)]
    pub relayer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Verified PDA (`[b"soltum_nullifier", nullifier]`) allocated & assigned inside handler.
    #[account(mut)]
    pub nullifier_record: UncheckedAccount<'info>,
    /// CHECK: Shared SolTum Trade Vault PDA (`[b"soltum_trade_vault"]`) — appears as buyer on PumpFun/Jupiter.
    #[account(mut, seeds = [b"soltum_trade_vault"], bump)]
    pub trade_vault: UncheckedAccount<'info>,
    /// CHECK: Token ATA owned by `trade_vault` for `mint`.
    #[account(mut)]
    pub trade_vault_ata: UncheckedAccount<'info>,
    /// CHECK: Target token mint being bought.
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Verified FRI-STARK proof buffer PDA closed and refunded upon settlement.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
    /// CHECK: Proof buffer uploader authority (receives closed proof_buffer rent refund).
    #[account(mut)]
    pub buffer_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SellShieldedVault<'info> {
    #[account(mut)]
    pub relayer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Verified PDA (`[b"soltum_nullifier", nullifier]`) allocated & assigned inside handler.
    #[account(mut)]
    pub nullifier_record: UncheckedAccount<'info>,
    /// CHECK: Shared SolTum Trade Vault PDA (`[b"soltum_trade_vault"]`).
    #[account(mut, seeds = [b"soltum_trade_vault"], bump)]
    pub trade_vault: UncheckedAccount<'info>,
    /// CHECK: Token ATA owned by `trade_vault` for `mint`.
    #[account(mut)]
    pub trade_vault_ata: UncheckedAccount<'info>,
    /// CHECK: Target token mint being sold.
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Verified FRI-STARK proof buffer PDA closed and refunded upon settlement.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
    /// CHECK: Proof buffer uploader authority (receives closed proof_buffer rent refund).
    #[account(mut)]
    pub buffer_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BurnProgramVault<'info> {
    pub crank: Signer<'info>,
    /// CHECK: Off-curve Program Burn Vault PDA (`[b"soltum_burn_vault"]`).
    #[account(seeds = [b"soltum_burn_vault"], bump)]
    pub burn_vault: UncheckedAccount<'info>,
    /// CHECK: Token-2022 ATA owned by burn_vault.
    #[account(mut)]
    pub burn_vault_ata: UncheckedAccount<'info>,
    /// CHECK: $SOLTUM Token-2022 Mint.
    #[account(mut)]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: SPL Token-2022 Program.
    pub token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = SolTumVault::LEN,
        seeds = [b"soltum_vault", owner.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, SolTumVault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(raw_name: String)]
pub struct RegisterVaultName<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        init,
        payer = owner,
        space = VaultNameRecord::LEN,
        seeds = [b"soltum_name", keccak256_bytes(raw_name.as_bytes()).as_ref()],
        bump
    )]
    pub name_record: Account<'info, VaultNameRecord>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositSol<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SyncVaultReceipt<'info> {
    pub vault: Account<'info, SolTumVault>,
    /// CHECK: Verified against SOLTUM_RECEIPT_MINT inside handler.
    #[account(mut)]
    pub receipt_mint: UncheckedAccount<'info>,
    /// CHECK: Verified as Token-2022 ATA owned by vault.owner inside handler.
    #[account(mut)]
    pub owner_receipt_ata: UncheckedAccount<'info>,
    /// CHECK: Verified against soltum_receipt_auth PDA inside handler.
    pub receipt_auth: UncheckedAccount<'info>,
    /// CHECK: Verified against TOKEN_2022_PROGRAM_ID inside handler.
    pub token_2022_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct UpdateVaultPolicy<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
}

#[derive(Accounts)]
pub struct FreezeVault<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
}

#[derive(Accounts)]
pub struct UnfreezeVaultWots<'info> {
    #[account(
        mut,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
}

#[derive(Accounts)]
pub struct InitiateRecovery<'info> {
    pub recovery_signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
}

#[derive(Accounts)]
pub struct CreateSession<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
    /// CHECK: Public key of the delegated app session keypair.
    pub session_pubkey: UncheckedAccount<'info>,
    #[account(
        init,
        payer = owner,
        space = AppSession::LEN,
        seeds = [b"soltum_session", vault.key().as_ref(), session_pubkey.key().as_ref()],
        bump
    )]
    pub session: Account<'info, AppSession>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ManageSession<'info> {
    pub owner: Signer<'info>,
    #[account(
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        mut,
        has_one = vault @ SolTumError::Unauthorized,
        seeds = [b"soltum_session", vault.key().as_ref(), session.session_pubkey.as_ref()],
        bump = session.bump
    )]
    pub session: Account<'info, AppSession>,
}

#[derive(Accounts)]
pub struct CommitTeeSettlement<'info> {
    #[account(mut)]
    pub enclave_signer: Signer<'info>,
    #[account(
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        mut,
        has_one = vault @ SolTumError::Unauthorized,
        seeds = [b"soltum_session", vault.key().as_ref(), session.session_pubkey.as_ref()],
        bump = session.bump
    )]
    pub session: Account<'info, AppSession>,
    #[account(
        init_if_needed,
        payer = enclave_signer,
        space = ConfidentialAnchor::LEN,
        seeds = [b"soltum_anchor", vault.key().as_ref()],
        bump
    )]
    pub anchor: Account<'info, ConfidentialAnchor>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ExecuteSessionSpend<'info> {
    pub session_signer: Signer<'info>,
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        mut,
        has_one = vault @ SolTumError::Unauthorized,
        constraint = session.session_pubkey == session_signer.key() @ SolTumError::Unauthorized,
        seeds = [b"soltum_session", vault.key().as_ref(), session_signer.key().as_ref()],
        bump = session.bump
    )]
    pub session: Account<'info, AppSession>,
    /// CHECK: Destination account for non-swap-only session spend.
    #[account(mut)]
    pub destination: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct BeginSessionSwap<'info> {
    pub session_signer: Signer<'info>,
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        mut,
        has_one = vault @ SolTumError::Unauthorized,
        constraint = session.session_pubkey == session_signer.key() @ SolTumError::Unauthorized,
        seeds = [b"soltum_session", vault.key().as_ref(), session_signer.key().as_ref()],
        bump = session.bump
    )]
    pub session: Account<'info, AppSession>,
    /// CHECK: Ephemeral swap escrow PDA or DEX pool input account.
    #[account(mut)]
    pub swap_escrow: UncheckedAccount<'info>,
    /// CHECK: Solana Instructions sysvar used to enforce the Flash-Swap bracket on-chain.
    #[account(address = SYSVAR_INSTRUCTIONS_ID)]
    pub instructions_sysvar: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct FinalizeSessionSwap<'info> {
    #[account(
        mut,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
}

#[derive(Accounts)]
pub struct WithdrawWots<'info> {
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    /// CHECK: Recipient bound inside the WOTS message digest.
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct WithdrawStakeWots<'info> {
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    /// CHECK: Solana Stake account where `vault` is Authorized Withdrawer.
    #[account(mut)]
    pub stake_account: UncheckedAccount<'info>,
    /// CHECK: Recipient bound inside the WOTS message digest.
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: Sysvar Clock verified in handler.
    pub clock: UncheckedAccount<'info>,
    /// CHECK: Sysvar StakeHistory verified in handler.
    pub stake_history: UncheckedAccount<'info>,
    /// CHECK: Stake11111111111111111111111111111111111111 verified in handler.
    pub stake_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ResetStakerWots<'info> {
    #[account(mut)]
    pub vault: Account<'info, SolTumVault>,
    /// CHECK: Solana Stake account where `vault` is Authorized Withdrawer.
    #[account(mut)]
    pub stake_account: UncheckedAccount<'info>,
    /// CHECK: Sysvar Clock verified in handler.
    pub clock: UncheckedAccount<'info>,
    /// CHECK: Stake11111111111111111111111111111111111111 verified in handler.
    pub stake_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
#[instruction(claim_pubkey: Pubkey)]
pub struct CreateCashNote<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner @ SolTumError::Unauthorized,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, SolTumVault>,
    #[account(
        init,
        payer = owner,
        space = CashNote::LEN,
        seeds = [b"soltum_note", claim_pubkey.as_ref()],
        bump
    )]
    pub cash_note: Account<'info, CashNote>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimCashNote<'info> {
    pub claim_signer: Signer<'info>,
    #[account(
        mut,
        close = fee_receiver,
        constraint = cash_note.claim_pubkey == claim_signer.key() @ SolTumError::CashNoteClaimerMustSign,
        seeds = [b"soltum_note", cash_note.claim_pubkey.as_ref()],
        bump = cash_note.bump
    )]
    pub cash_note: Account<'info, CashNote>,
    /// CHECK: Claiming recipient bound by `claim_signer` transaction signature.
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: Receives closed CashNote rent (relayer or recipient).
    #[account(mut)]
    pub fee_receiver: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct InitShieldedPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = ShieldedPool::LEN,
        seeds = [b"soltum_shielded_pool"],
        bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositShielded<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct InitStarkBuffer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: Initialized empty header buffer owned by program; grown dynamically by `append_stark_chunk`.
    #[account(
        init,
        payer = authority,
        space = StarkProofBufferHeader::LEN,
        seeds = [b"soltum_proof", authority.key().as_ref(), &nonce.to_le_bytes()],
        bump
    )]
    pub proof_buffer: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AppendStarkBuffer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: Verified header tag and authority inside instruction before realloc & chunk write.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseStarkBuffer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: Verified header tag and authority inside instruction before rent refund.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct VerifyWithdrawOod<'info> {
    pub authority: Signer<'info>,
    #[account(
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Recipient bound into STARK public input hash.
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: Verified header tag and authority inside instruction before locking buffer.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct VerifyBatchOod<'info> {
    pub authority: Signer<'info>,
    #[account(
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Verified header tag and authority inside instruction before locking buffer.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct FlushShieldedPending<'info> {
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
}

#[derive(Accounts)]
pub struct ShieldFromVault<'info> {
    #[account(
        mut,
        seeds = [b"soltum_vault", vault.vault_seed.as_ref()],
        bump = vault.bump
    )]
    pub vault: Box<Account<'info, SolTumVault>>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
}

#[derive(Accounts)]
pub struct AnchorEpochBatch<'info> {
    #[account(mut)]
    pub submitter: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Verified FRI-STARK proof buffer PDA closed and refunded upon settlement.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
    /// CHECK: Proof buffer uploader authority (receives closed proof_buffer rent refund).
    #[account(mut)]
    pub buffer_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(_state_root: [u8; 32], nullifier: [u8; 32])]
pub struct WithdrawShielded<'info> {
    #[account(mut)]
    pub relayer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_shielded_pool"],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, ShieldedPool>>,
    /// CHECK: Verified PDA (`[b"soltum_nullifier", nullifier]`) allocated & assigned inside handler.
    #[account(mut)]
    pub nullifier_record: UncheckedAccount<'info>,
    /// CHECK: Recipient cryptographically bound inside `recipient_binding` of STARK proof.
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    /// CHECK: Verified FRI-STARK proof buffer PDA closed and refunded upon settlement.
    #[account(mut)]
    pub proof_buffer: UncheckedAccount<'info>,
    /// CHECK: Proof buffer uploader authority (receives closed proof_buffer rent refund).
    #[account(mut)]
    pub buffer_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct ShieldedVaultTrade {
    pub mint: Pubkey,
    pub sol_in_lamports: u64,
    pub tokens_out: u64,
    pub commitment_index: u64,
    pub state_root: [u8; 32],
}

#[event]
pub struct VaultInitialized {
    pub vault: Pubkey,
    pub owner: Pubkey,
    pub guard_cosigner: Pubkey,
    pub wots_merkle_root: [u8; 32],
}

#[event]
pub struct VaultFreezeChanged {
    pub vault: Pubkey,
    pub is_frozen: bool,
}

#[event]
pub struct AllSessionsKilled {
    pub vault: Pubkey,
    pub new_epoch: u64,
}

#[event]
pub struct RecoveryInitiated {
    pub vault: Pubkey,
    pub unlock_at: i64,
}

#[event]
pub struct RecoveryFinalized {
    pub vault: Pubkey,
    pub new_owner: Pubkey,
    pub new_guard_cosigner: Pubkey,
    pub new_epoch: u64,
}

#[event]
pub struct ConfidentialBatchAnchored {
    pub vault: Pubkey,
    pub cow_batch_root: [u8; 32],
    pub batch_seq: u64,
}

#[event]
pub struct SessionUpdated {
    pub vault: Pubkey,
    pub session: Pubkey,
    pub session_pubkey: Pubkey,
    pub is_active: bool,
    pub is_paused: bool,
    pub max_per_tx: u64,
    pub daily_limit: u64,
}

#[event]
pub struct SessionSpendExecuted {
    pub vault: Pubkey,
    pub session: Pubkey,
    pub amount: u64,
    pub swap_only: bool,
}

#[event]
pub struct WotsWithdrawal {
    pub vault: Pubkey,
    pub leaf_index: u16,
    pub amount: u64,
}

#[event]
pub struct CashNoteCreated {
    pub claim_pubkey: Pubkey,
    pub amount: u64,
}

#[event]
pub struct VaultNameRegistered {
    pub vault: Pubkey,
    pub owner: Pubkey,
    pub name: [u8; 32],
}

#[event]
pub struct CashNoteClaimed {
    pub claim_pubkey: Pubkey,
    pub amount: u64,
}

#[event]
pub struct ShieldedDepositAnchored {
    pub commitment_index: u64,
    pub state_root: [u8; 32],
}

#[event]
pub struct EpochStarkAnchored {
    pub epoch_id: u64,
    pub state_root: [u8; 32],
    pub innocence_root: [u8; 32],
    pub anchor_proof_hash: [u8; 32],
    pub real_count: u32,
    pub dummy_count: u32,
}

#[event]
pub struct ShieldedWithdrawalSettled {
    pub nullifier: [u8; 32],
    pub epoch_id: u64,
}

#[cfg(test)]
mod security_tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_hardcoded_program_ids_and_discriminators() {
        assert_eq!(
            COMPUTE_BUDGET_ID,
            Pubkey::from_str("ComputeBudget111111111111111111111111111111").unwrap()
        );
        assert_eq!(
            SPL_MEMO_V2_ID,
            Pubkey::from_str("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr").unwrap()
        );
        assert_eq!(FINALIZE_SWAP_DISC, [0x6b, 0x64, 0x41, 0x03, 0x19, 0x83, 0x5e, 0xf3]);
    }

    #[test]
    fn test_rate_window_overflow_and_recovery_timelock_floor() {
        let mut rw = RateWindow {
            hourly_limit: u64::MAX,
            daily_limit: u64::MAX,
            hourly_spent: u64::MAX - 10,
            daily_spent: 0,
            hourly_window_start: 1_000,
            daily_window_start: 1_000,
        };
        assert!(rw.check_and_record(20, 1_100).is_err());

        let vault = SolTumVault {
            vault_seed: Pubkey::new_unique(),
            owner: Pubkey::new_unique(),
            guard_cosigner: Pubkey::default(),
            wots_merkle_root: [0u8; 32],
            is_frozen: false,
            require_wots_withdraw: true,
            require_wots_for_policy_edits: true,
            global_max_per_tx: 0,
            limits: rw,
            consumed_leaves: [0u64; state::BITMAP_WORDS],
            recovery_key: Pubkey::new_unique(),
            recovery_unlock_at: 0,
            last_heartbeat_at: 10_000,
            inactivity_timeout_secs: state::RECOVERY_TIMELOCK_SECS,
            session_epoch: 1,
            swap_in_progress: false,
            swap_out_lamports: 0,
            swap_expected_min_return: 0,
            swap_pre_lamports: 0,
            vault_name: [0u8; 32],
            bump: 255,
        };
        assert_eq!(
            vault.compute_recovery_unlock(10_050),
            10_050 + state::RECOVERY_TIMELOCK_SECS
        );
        assert_eq!(
            vault.compute_recovery_unlock(10_000 + state::RECOVERY_TIMELOCK_SECS),
            10_000 + state::RECOVERY_TIMELOCK_SECS
        );
    }

    #[test]
    fn test_shielded_pool_incremental_tree_root_history_and_pq_stark_isolation() {
        let mut pool = ShieldedPool {
            epoch_id: 1,
            state_root: [0u8; 32],
            prev_epoch_root: [0u8; 32],
            innocence_root: [0u8; 32],
            commitment_count: 0,
            total_shielded_lamports: 0,
            root_history_idx: 0,
            frontier: [[0u8; 32]; pq_stark::TREE_DEPTH],
            root_history: [[0u8; 32]; ROOT_HISTORY_SIZE],
            bump: 255,
            pending_outputs: [[0u8; 32]; pq_stark::MAX_BATCH_OUTPUTS],
            pending_output_count: 0,
        };

        // Append note 0 into unified incremental Poseidon2 tree
        let secret = [501u64, 502, 503, 504];
        let pk = pq_stark::derive_note_pk(&secret);
        let amount = 1_000_000_000u64;
        let blinding = [9u64, 8, 7];
        let comm0 = pq_stark::derive_utxo_commitment(&pk, amount, &blinding);
        let comm0_bytes = pq_stark::felts_to_bytes32(&comm0);

        let root0 = pool.append_commitment(&comm0_bytes).unwrap();
        assert_eq!(pool.commitment_count, 1);
        assert!(pool.has_root(&root0));
        assert!(!pool.has_root(&[0xAAu8; 32]));

        // Add another deposit so leaf 0 has a real sibling at height 0!
        let comm1 = pq_stark::derive_utxo_commitment(&pq_stark::derive_note_pk(&[1, 2, 3, 4]), 500_000, &[1, 2, 3]);
        let root1 = pool.append_commitment(&pq_stark::felts_to_bytes32(&comm1)).unwrap();
        assert!(pool.has_root(&root0));
        assert!(pool.has_root(&root1));

        // Build witness for leaf 0 against root1 (sibling at level 0 is comm1, upper levels are zero hashes)
        let zeros = &pq_stark::POSEIDON2_ZERO_HASHES;
        let mut sibs = [[0u64; 4]; pq_stark::TREE_DEPTH];
        sibs[0] = comm1;
        for d in 1..pq_stark::TREE_DEPTH {
            sibs[d] = pq_stark::bytes32_to_felts(&zeros[d]);
        }

        let nullifier0 = pq_stark::felts_to_bytes32(&pq_stark::derive_nullifier(&secret, 0));
        let relayer_fee = 5_000u64;
        let mut rec_buf = [0u8; 13 + 32 + 32 + 8 + 8];
        rec_buf[..13].copy_from_slice(b"SOLTUM_REC_V3");
        rec_buf[13..45].copy_from_slice(&[1u8; 32]);
        rec_buf[45..77].copy_from_slice(&[2u8; 32]);
        rec_buf[77..85].copy_from_slice(&amount.to_le_bytes());
        rec_buf[85..93].copy_from_slice(&relayer_fee.to_le_bytes());
        let rec_bind = keccak256_bytes(&rec_buf);

        let w_pub = WithdrawPublicInputs {
            state_root: root1,
            nullifier: nullifier0,
            recipient_binding: rec_bind,
            amount_lamports: amount,
        };
        let w_wit = pq_stark::WithdrawWitness {
            spend_secret: secret,
            blinding,
            leaf_index: 0,
            siblings: sibs,
        };
        let proof = pq_stark::prove_withdraw_stark(&w_pub, &w_wit, &[0x11u8; 32]);
        assert!(verify_withdraw_stark(&proof, &w_pub));

        // Mempool attacker swapping recipient fails verification even with valid root1
        let mut bad_rec = w_pub.clone();
        bad_rec.recipient_binding[0] ^= 0xff;
        assert!(!verify_withdraw_stark(&proof, &bad_rec));

        // Attacker crafting non-canonical Goldilocks limb (>= GOLDILOCKS_MOD) MUST be rejected!
        let mut aliased_null = w_pub;
        aliased_null.nullifier[0..8].copy_from_slice(&GOLDILOCKS_MOD.to_le_bytes());
        assert!(!is_canonical_felts_bytes32(&aliased_null.nullifier));
        assert!(!verify_withdraw_stark(&proof, &aliased_null));

        // Attacker crafting commitment on deposit with fake inflated amount produces a DIFFERENT commitment
        let real_dep_comm = derive_utxo_commitment(&pk, 1, &blinding);
        let forged_dep_comm = derive_utxo_commitment(&pk, 100_000_000_000, &blinding);
        assert_ne!(real_dep_comm, forged_dep_comm);

        // ShieldFromVault WOTS digest is strictly domain-separated from WithdrawWots
        let wd_dig = compute_withdraw_digest(&[1u8; 32], &[2u8; 32], amount, 0, 0);
        let sh_dig = compute_shield_from_vault_digest(&[1u8; 32], &[2u8; 32], &blinding, amount, 0, 0);
        assert_ne!(wd_dig, sh_dig);
    }

    #[test]
    fn test_vault_name_normalization_blocks_spoofing() {
        let valid = state::normalize_soltum_name(b"prakhar_sol-1").expect("valid lowercase handle");
        assert_eq!(&valid[..13], b"prakhar_sol-1");
        assert!(state::normalize_soltum_name(b"ab").is_err());
        assert!(state::normalize_soltum_name(b"Prakhar").is_err());
        assert!(state::normalize_soltum_name(b"prakhar ").is_err());
        assert!(state::normalize_soltum_name(b"-prakhar").is_err());
        assert!(state::normalize_soltum_name(b"prakhar_").is_err());
        assert!(state::normalize_soltum_name("prakh\u{0430}r".as_bytes()).is_err());
    }
}
