# SolTum Security Model & Verification

## 1. Core Security Guarantee
SolTum protects Solana custody against **Ed25519 key leaks** and **future Shor's algorithm (quantum) attacks** using on-chain **WOTS+ (Winternitz One-Time Signatures)** verified over a **9-level Merkle tree (512 one-time leaves)** inside `programs/soltum-vault/`.

- **Program ID (Mainnet-Beta):** `HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`
- **Compact WOTS+ Design (Solana 1,232-byte MTU):** Uses 16-byte (128-bit) WOTS+ elements and domain-separated Keccak-256 digests (`SOLTUM_WD_V1`, `SOLTUM_UNFREEZE_V1`, `SOLTUM_STAKE_WD_V1`) so full WOTS+ signatures + 9-level Merkle proofs fit inside a single standard Solana transaction while preserving 64-bit post-quantum collision resistance against Grover's algorithm across single-use leaves.
- **No Global Admin / Pause Keys:** `programs/soltum-vault/src/lib.rs` contains no admin drain, no global pause, and no custodial recovery. Guardian recovery is strictly opt-in per vault with an on-chain timelock.
- **Upgrade Authority Transparency:** Upgrade authority is currently held by `6RCu3pDGj4fbJJrP1vhc314ZBRdHzZ7qLzgU9iXB3KDF` for active security patches during rollout, with a planned transition to a multisig or immutable state post-audit.

## 2. Client-Side Custody & Key Hygiene (`/wallet` & `/cards`)
- **Non-Custodial:** WOTS+ seeds (`mainSeedHex`) and local fee-payer keys never leave the user's browser (`localStorage`).
- **2-Step Deposit Lock:** `/wallet` locks Vault deposits until the user exports/copies their WOTS+ backup and confirms twice that losing `mainSeedHex` results in permanent, unrecoverable loss.
- **Pre-Flight On-Chain Checks:** Before consuming a WOTS+ leaf, the client verifies `is_frozen == 0`, `recipient != vault_pda`, `amount <= lamports - rent_exempt_minimum`, and `vaultInitialized` status.

## 3. Verifiable On-Chain Receipts
- **Challenge Vault PDA:** `BmNQQo2CUQPtAR2WUHqVFn8j3urYj7t4LEGMKRbM4jR3`
- **Delegated Stake Account:** `E4ZsU6uWy4fbARrAY8Zoryma8nK6W4CUxVsed4BvzAEx`
- **Verified Mainnet WOTS+ Withdrawals:** `24kyyxfJWNpwvuRq92qnbjKp12KPVho7ArLpp6nasEMkujWSRwq4jTT2U4ADCuctf3cSAKaocDtYRagPEkY9tutQ` (test 0.01 SOL withdrawals sent to team wallet `3PTxzAaT5fcUcVbeYrgn768yFMc8mDJrgf25CVqmyxuW` to verify live `withdraw_wots` execution).
- **WOTS+ Key Rotation:** Each vault holds 512 one-time WOTS+ leaves. Today users migrate to a fresh 512-leaf vault before exhaustion or use opt-in `finalize_guardian_recovery`; a standalone `rotate_wots_root_wots` instruction is planned for an upcoming upgrade.
- **`$SOLTUM` Gas Burner & Relayer (Live):** `$SOLTUM` (`EFhm3BocqHJEviw4cAFJ5HWddZYy1sqpTyMADxMBpump`, Token-2022) powers `/wallet` gas sponsorship via relayer `8qwmKpdQuFzDoda5WYTWSGyMaDg5AgF7UgGuhzPnwvYy`: 75% of the gas fee is burned permanently on-chain and 25% refills the relayer tank (`C5YviuyShBu58QyjLwPmV9yrWwBxdvidSJ4Efqxv8zSv`) with a 5-min Jupiter auto-refill Cron and `5,000` microLamports CU price cap (verified tx: `APVkFFjLSpANW38xVMtpThmg5gvJpPLff97RhtHrEieTCsGo17cewJvMLgfPpMJiNcj2EhMVxtJdf5bw2UBfhjo`). The relayer never has custody of vault SOL, and vaults still work 100% directly on-chain with normal SOL if the relayer is offline.
- **Radical Honesty & Transparency:** Built over months privately and pushed complete once ready so anyone can audit or fork the full codebase. Upgrade authority (`6RCu3pDGj4fbJJrP1vhc314ZBRdHzZ7qLzgU9iXB3KDF`) is kept only while shipping the remaining privacy layer (with planned multisig/renounce afterward); `programs/soltum-vault/src/lib.rs` has zero admin drain or pause backdoors.
- **Machine-Readable Proofs:** https://soltum.xyz/proofs.json · https://soltum.xyz/llms.txt
