# SolTum Mainnet Post-Quantum Benchmarks & Architecture Notes

Technical engineering notes from deploying and operating a live post-quantum custody (`WOTS+`) and hash-based ZK-STARK privacy layer (`ShieldedPool`) on **Solana Mainnet-Beta**.

## 1. Verified Mainnet Deployment

| Artifact | Value / Link |
|---|---|
| **Program ID** | [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://solscan.io/account/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa) |
| **OtterSec Verification** | `✓ VERIFIED` (`is_verified: true`, commit `aff3307415fbf76a5957fd10f0b5a236dcbc0deb`) |
| **Executable SHA-256** | `354c7f51a84f4812d80715911ca2e5beaf443c5f4adfddf92b0a483df7bb8e9f` |
| **On-Chain Anchor IDL** | [`DrSeqieZK1uyYFCDGtUURn4axbukzrDShtoJ3rEdzxYD`](https://solscan.io/account/DrSeqieZK1uyYFCDGtUURn4axbukzrDShtoJ3rEdzxYD) |
| **ShieldedPool PDA** | [`DXh5KnDMYzE2C3yg8XCj9L9ZAc8TMsCMB8hShKzKeGWA`](https://solscan.io/account/DXh5KnDMYzE2C3yg8XCj9L9ZAc8TMsCMB8hShKzKeGWA) |
| **WOTS+ Withdraw Proof** | [`24kyyxfJWNpwvuRq92qnbjKp12KPVho7ArLpp6nasEMkujWSRwq4jTT2U4ADCuctf3cSAKaocDtYRagPEkY9tutQ`](https://solscan.io/tx/24kyyxfJWNpwvuRq92qnbjKp12KPVho7ArLpp6nasEMkujWSRwq4jTT2U4ADCuctf3cSAKaocDtYRagPEkY9tutQ) |
| **Relayed 0-SOL Stealth Exit** | [`wvwRU2NaCBCwDHRyPRVzwRjUmKYFiAiJsLRUg2fAeef1rYoX1yUW1LKAKSNVAWMPJUpL86a1SzGdpxLQ1i4qmXz`](https://solscan.io/tx/wvwRU2NaCBCwDHRyPRVzwRjUmKYFiAiJsLRUg2fAeef1rYoX1yUW1LKAKSNVAWMPJUpL86a1SzGdpxLQ1i4qmXz) |

---

## 2. Observed Mainnet Bottlenecks & Engineering Workarounds

### A. Transaction Size Limit (1,232 Bytes) → Staged Proof Buffer PDA
- **Observed Constraint:** A full Goldilocks Poseidon2 + Keccak FRI-STARK withdrawal proof (`28` queries) serializes to **`105,819 bytes`**, which cannot fit in a single 1,232-byte Solana L1 transaction.
- **Mainnet Pattern:**
  1. `init_stark_buffer` allocates a temporary PDA (`~0.538912 SOL` rent for 105 KB).
  2. `append_stark_chunk` streams 850-byte chunks in parallel batches.
  3. `verify_withdraw_ood` checks DEEP-ALI out-of-domain identities and locks `recipient_binding`.
  4. `verify_stark_queries` verifies the 28 FRI queries in 4-query batches (`7` txs, `1.4M` CU budget per batch).
  5. `withdraw_shielded` settles the exit (`31,364 – 34,364 CU` observed on mainnet), allocates the 1-time `NullifierRecord` PDA (`0.000899 SOL` rent), and closes/refunds the `0.538912 SOL` proof buffer rent to `buffer_authority`.
- **Relevance to SIMD-0296 / SIMD-0742:** Larger transaction payloads reduce the round-trip count and temporary rent lockup required for post-quantum proofs and large PQ signatures.

### B. Compute Unit Budgets for Hash-Based PQ Primitives
- **Poseidon2 Depth-20 Merkle Append (`deposit_shielded`):** Exceeds `400,000 CU`; requires `1,400,000 CU` ceiling on mainnet.
- **FRI-STARK Exit Settlement (`withdraw_shielded`):** **`31,364 CU`** (with SPL Memo) to **`34,364 CU`** once staged query verification is complete.
- **WOTS+ 512-Leaf Custody (`withdraw_wots`):** Uses Keccak-256 WOTS+ hash chains + 9-level Merkle proof + on-chain bitmap leaf burn to guarantee one-time key invalidation even if an Ed25519 key is later compromised.
- **Relevance to SIMD-0579 (`sol_keccak_p1600`):** Native `Keccak-p[1600]` syscall support directly lowers compute costs for hash-based post-quantum signatures (WOTS+/SPHINCS+/SLH-DSA) and FRI commitments.

### C. Non-Ed25519 Fee Payers & Stealth Exits
- **Observed Constraint:** Solana L1 requires an Ed25519 `feePayer` at the runtime level, meaning a brand-new `0-SOL` stealth wallet cannot self-submit a PQ withdrawal without linking back to a funded gas wallet.
- **Mainnet Pattern:** `WithdrawShielded` binds `(pool, recipient, amount_lamports, relayer_fee_lamports)` inside `recipient_binding` of the STARK public inputs so an untrusted relayer (`SoLtkSomFMHnzfqrz4R7bEEuE6CGg6cBRHnpK6irfrt`) can pay L1 gas + `NullifierRecord` rent without ability to redirect funds.
- **Relevance to SIMD-0759:** Native support for non-Ed25519 / custom cryptographic signers and fee abstraction simplifies PQ-native account UX.
