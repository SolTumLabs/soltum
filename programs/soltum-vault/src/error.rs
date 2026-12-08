use anchor_lang::prelude::*;

#[error_code]
pub enum SolTumError {
    #[msg("Vault is currently frozen. No transfers or trades allowed.")]
    VaultFrozen,
    #[msg("Unauthorized signer for this SolTum Vault action.")]
    Unauthorized,
    #[msg("Missing required SolTum 2nd-Lock Guard co-signature.")]
    MissingGuardCoSigner,
    #[msg("Session is revoked or inactive.")]
    SessionInactive,
    #[msg("Session is currently paused by the vault owner.")]
    SessionPaused,
    #[msg("Session has expired.")]
    SessionExpired,
    #[msg("Session invalidated by global vault session_epoch kill switch.")]
    SessionEpochRevoked,
    #[msg("Amount exceeds per-transaction limit.")]
    ExceedsPerTxLimit,
    #[msg("Amount exceeds hourly spending limit.")]
    ExceedsHourlyLimit,
    #[msg("Amount exceeds daily spending limit.")]
    ExceedsDailyLimit,
    #[msg("Swap-only session must use begin_session_swap / finalize_session_swap bracket.")]
    UseFlashSwapBracket,
    #[msg("Missing required DEX swap or finalize_session_swap instruction in atomic transaction.")]
    MissingSwapFinalizeInstruction,
    #[msg("A flash-swap bracket is already in progress on this vault.")]
    ActiveSwapPending,
    #[msg("No flash-swap bracket is currently active on this vault.")]
    NoPendingSwap,
    #[msg("Swap return amount is below minimum expected return.")]
    SwapReturnInsufficient,
    #[msg("Target instruction program is not allowed by this session policy.")]
    ProgramNotAllowed,
    #[msg("Invalid Winternitz one-time signature or checksum mismatch.")]
    InvalidWotsSignature,
    #[msg("Invalid Merkle inclusion proof for WOTS leaf.")]
    InvalidMerkleProof,
    #[msg("WOTS one-time key index already consumed (replay/reuse blocked).")]
    WotsLeafAlreadyConsumed,
    #[msg("WOTS leaf index out of bounds (must be < 1024).")]
    WotsIndexOutOfBounds,
    #[msg("WOTS withdrawal authorization has expired.")]
    WotsDigestExpired,
    #[msg("Cash Note claimer signature does not match the note's one-time public key.")]
    CashNoteClaimerMustSign,
    #[msg("Insufficient vault balance.")]
    InsufficientBalance,
    #[msg("Arithmetic overflow.")]
    MathOverflow,
    #[msg("Guardian recovery key is not configured on this vault.")]
    RecoveryKeyNotSet,
    #[msg("No guardian recovery countdown is currently active.")]
    RecoveryNotInitiated,
    #[msg("7-day guardian recovery timelock has not elapsed yet.")]
    RecoveryTimelockActive,
    #[msg("This vault requires a post-quantum WOTS proof to edit global security policy.")]
    WotsPolicyEditRequired,
    #[msg("Session is currently delegated to a Private Ephemeral Rollup (TEE); commit/undelegate first.")]
    SessionDelegatedToTee,
    #[msg("Shielded UTXO commitment must be non-zero.")]
    InvalidShieldedCommitment,
    #[msg("Nullifier does not bind the claiming recipient, amount, and leaf index.")]
    NullifierRecipientMismatch,
    #[msg("Epoch ID must advance monotonically by +1.")]
    EpochSequenceInvalid,
    #[msg("Epoch batch must include at least 2 dummy cover notes to eliminate timing correlation.")]
    InsufficientDummyCover,
    #[msg("Shielded UTXO Merkle branch verification failed against current or previous epoch root.")]
    InvalidShieldedMerkleBranch,
    #[msg("Post-quantum FRI-STARK proof verification failed.")]
    InvalidStarkProof,
    #[msg("Referenced state_root does not exist in ShieldedPool root_history.")]
    InvalidStateRootHistory,
    #[msg("Batch output commitments must be strictly lexicographically sorted and non-zero.")]
    OutputsNotSorted,
    #[msg("STARK proof buffer is malformed, incomplete, or owned by the wrong signer.")]
    InvalidProofBuffer,
    #[msg("Duplicate or zero active nullifier supplied to epoch batch.")]
    DuplicateNullifier,
    #[msg("Missing or mismatched NullifierRecord PDA in remaining_accounts.")]
    NullifierRecordMissing,
    #[msg("Vault name must be 3-24 lowercase ASCII chars [a-z0-9_-], starting/ending alphanumeric.")]
    InvalidVaultName,
    #[msg("This vault already has an immutable SolTum name registered.")]
    VaultNameAlreadyRegistered,
}
