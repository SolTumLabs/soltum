//! ARCHIVED EARLY DEVNET PROTOTYPE — NOT USED ON MAINNET.
//! The live Solana Mainnet-Beta program (WOTS+ withdrawals, freeze/unfreeze,
//! stake WOTS+ withdrawals, and ZK-STARK verifier) is in `programs/soltum-vault/`.

use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa");

#[program]
pub mod soltum_devnet {
    use super::*;

    /// Initialize a user's Devnet SolTum Vault PDA with a 32-byte commitment root.
    pub fn init_vault(ctx: Context<InitVault>, root: [u8; 32]) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.authority = ctx.accounts.authority.key();
        vault.commitment_root = root;
        vault.nonce = 0;
        vault.bump = ctx.bumps.vault;

        emit!(VaultInitialized {
            authority: vault.authority,
            commitment_root: root,
        });
        Ok(())
    }

    /// Deposit SOL into the Devnet Vault PDA.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, DevnetError::ZeroAmount);
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.authority.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        );
        system_program::transfer(cpi_ctx, amount)?;
        Ok(())
    }

    /// Anchor a new commitment root on Devnet.
    pub fn update_commitment(ctx: Context<UpdateCommitment>, new_root: [u8; 32]) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.commitment_root = new_root;
        vault.nonce = vault.nonce.saturating_add(1);

        emit!(CommitmentUpdated {
            authority: vault.authority,
            commitment_root: new_root,
            nonce: vault.nonce,
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + 32 + 32 + 8 + 1,
        seeds = [b"soltum_vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, DevnetVault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_vault", authority.key().as_ref()],
        bump = vault.bump,
        has_one = authority
    )]
    pub vault: Account<'info, DevnetVault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateCommitment<'info> {
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"soltum_vault", authority.key().as_ref()],
        bump = vault.bump,
        has_one = authority
    )]
    pub vault: Account<'info, DevnetVault>,
}

#[account]
pub struct DevnetVault {
    pub authority: Pubkey,
    pub commitment_root: [u8; 32],
    pub nonce: u64,
    pub bump: u8,
}

#[event]
pub struct VaultInitialized {
    pub authority: Pubkey,
    pub commitment_root: [u8; 32],
}

#[event]
pub struct CommitmentUpdated {
    pub authority: Pubkey,
    pub commitment_root: [u8; 32],
    pub nonce: u64,
}

#[error_code]
pub enum DevnetError {
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
}
