<p align="center">
  <img src="https://raw.githubusercontent.com/SolTumLabs/soltum/main/docs/media/soltum-banner-anim.gif" alt="SolTum — Quantum Safety Layer on Solana" width="100%" />
</p>

<h1 align="center">soltum</h1>

<p align="center">
  <strong>The Post-Quantum Privacy & Safety Layer on top of Solana.</strong><br/>
  Because leaving your Ed25519 public key raw on-chain in 2026 is basically leaving your house keys taped to the front door.
</p>

<p align="center">
  <a href="https://soltum.xyz"><strong>soltum.xyz</strong></a> ·
  <a href="https://soltum.xyz/wallet"><strong>Quantum Wallet PWA</strong></a> ·
  <a href="https://soltum.xyz/cards"><strong>Cards</strong></a> ·
  <a href="https://soltum.xyz/scan"><strong>Quantum Scanner</strong></a> ·
  <a href="https://soltum.xyz/llms.txt"><strong>llms.txt</strong></a> ·
  <a href="https://soltum.xyz/proofs.json"><strong>proofs.json</strong></a> ·
  <a href="https://x.com/SoltumXYZ"><strong>X (@SoltumXYZ)</strong></a>
</p>

---

## Verifiable Mainnet Proofs & Security Logic (Read First)

- **Mainnet-Beta Program ID:** [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://solscan.io/account/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa) ([`programs/soltum-vault/`](programs/soltum-vault/src/lib.rs))
- **Live Challenge Vault (~4.95 SOL):** [`BmNQQo2CUQPtAR2WUHqVFn8j3urYj7t4LEGMKRbM4jR3`](https://solscan.io/account/BmNQQo2CUQPtAR2WUHqVFn8j3urYj7t4LEGMKRbM4jR3) (3.95 SOL liquid) + Stake [`E4ZsU6uWy4fbARrAY8Zoryma8nK6W4CUxVsed4BvzAEx`](https://solscan.io/account/E4ZsU6uWy4fbARrAY8Zoryma8nK6W4CUxVsed4BvzAEx) (1.00 SOL staked)
- **Verified Mainnet WOTS+ Withdraw Proof:** [`24kyyxfJWNpwvuRq92qnbjKp12KPVho7ArLpp6nasEMkujWSRwq4jTT2U4ADCuctf3cSAKaocDtYRagPEkY9tutQ`](https://solscan.io/tx/24kyyxfJWNpwvuRq92qnbjKp12KPVho7ArLpp6nasEMkujWSRwq4jTT2U4ADCuctf3cSAKaocDtYRagPEkY9tutQ)
- **Security Model & Transparency:** [`SECURITY.md`](SECURITY.md) (no admin drain or pause backdoors; non-custodial WOTS+ 512-leaf Merkle verification; deployer upgrade authority disclosed)
- **Mainnet PQ Benchmarks & SIMD Notes:** [`docs/MAINNET_PQ_BENCHMARKS.md`](docs/MAINNET_PQ_BENCHMARKS.md) (observed mainnet CU costs, 105 KB staged FRI-STARK buffer architecture, OtterSec `✓ VERIFIED` hash `354c7f51...`)
- **Agent / Crawler Endpoints:** [`https://soltum.xyz/llms.txt`](https://soltum.xyz/llms.txt) · [`https://soltum.xyz/proofs.json`](https://soltum.xyz/proofs.json)

| Core Protection | On-Chain Enforcement (`programs/soltum-vault/`) |
|---|---|
| **WOTS+ Withdrawals (`withdraw_wots`)** | Verifies Keccak digest + WOTS+ chains + 9-level Merkle proof + bitmap leaf burn ([`lib.rs#L1010`](programs/soltum-vault/src/lib.rs#L1010)) |
| **Atomic Freeze & WOTS+ Unfreeze** | Owner freezes (`freeze_vault`); unfreeze requires `SOLTUM_UNFREEZE_V1` WOTS+ proof ([`lib.rs#L610`](programs/soltum-vault/src/lib.rs#L610)) |
| **Stake WOTS+ Withdrawals** | `withdraw_stake_wots` enforces WOTS+ proof before Stake CPI withdraw ([`lib.rs#L1086`](programs/soltum-vault/src/lib.rs#L1086)) |
| **FRI-STARK Verifier** | Post-quantum STARK OOD + query verification ([`pq_stark.rs`](programs/soltum-vault/src/pq_stark.rs)) |

---

## Wait... why should I panic? (explained like you're 5)

Every time you click **"Approve"** on a normal Solana wallet, your **Ed25519 public key** gets stamped on-chain forever.

Right now, that's fine. When quantum computers scale up (hello Shor's algorithm), **any exposed public key can be reverse-engineered into your private key**. Not *"maybe"* — **math literally guarantees it**.

> *"Imagine waking up in 2028 and finding out a spicy cryogenic fridge speedran your seed phrase in 4 seconds."*  
> — Sleep-deprived crypto devs everywhere

<p align="center">
  <img src="https://raw.githubusercontent.com/SolTumLabs/soltum/main/docs/media/soltum-kinetic-motion.gif" alt="SolTum Quantum Panic & Safety Explainer" width="100%" />
</p>

---

## What SolTum Labs Actually Builds (no PhD jargon, we promise)

**SolTum** sits on top of Solana as a **Quantum Safety Layer**. Instead of raw-dogging your main key on-chain, we wrap your SOL in math that quantum computers can't crack:

- **Throwaway Locks (`WOTS+`)**: Every signature uses a one-time key and burns it immediately. Even if a quantum computer cracks an old signature, congrats — the lock is already dead.
- **Math Shields (`FRI-STARK`)**: Client-side zero-knowledge proofs verify you're allowed to spend *without* ever revealing your real key.
- **Quantum Exposure Scanner (`/scan`)**: Paste any Solana address and find out in 1 second if your public key is already exposed on-chain. (Spoiler: if you've ever sent a tx, you might want to sit down.)
- **Vault Control OS (`/dashboard`)**: Sub-wallets, hourly/daily spend caps, and a literal **Panic Lockdown** button for when things get weird.
- **Gasless Cash Notes**: Hash-locked vouchers you can claim without exposing your main wallet.

<p align="center">
  <img src="https://raw.githubusercontent.com/SolTumLabs/soltum/main/docs/media/soltum-vault-monolith.gif" alt="SolTum Quantum Vault Core" width="100%" />
</p>

---

## Live On-Chain Program & Security Verification

Deployed and live on **Solana Mainnet-Beta** (`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`). Every core security claim is implemented in Rust inside [`programs/soltum-vault/`](programs/soltum-vault/src/lib.rs):

| Feature | On-Chain Instruction | Source |
|---|---|---|
| **WOTS+ One-Time Withdrawals** | `withdraw_wots` (Keccak digest + WOTS+ + 9-level Merkle proof) | [`programs/soltum-vault/src/lib.rs`](programs/soltum-vault/src/lib.rs#L1010) |
| **Atomic Freeze & WOTS+ Unfreeze** | `freeze_vault`, `unfreeze_vault_wots` (`SOLTUM_UNFREEZE_V1`) | [`programs/soltum-vault/src/lib.rs`](programs/soltum-vault/src/lib.rs#L610) |
| **Stake WOTS+ Withdrawals** | `withdraw_stake_wots` (`SOLTUM_STAKE_WD_V1` + Stake CPI) | [`programs/soltum-vault/src/lib.rs`](programs/soltum-vault/src/lib.rs#L1086) |
| **Post-Quantum FRI-STARK Verifier** | `verify_withdraw_ood`, `verify_stark_queries`, `withdraw_shielded` | [`programs/soltum-vault/src/pq_stark.rs`](programs/soltum-vault/src/pq_stark.rs) |
| **No Admin / Pause Backdoors** | Vault authority enforced per-PDA; opt-in timelocked recovery only | [`programs/soltum-vault/src/state.rs`](programs/soltum-vault/src/state.rs) |

| Network | Program | Address |
|---|---|---|
| **Solana Mainnet-Beta** | `soltum_vault` | [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://solscan.io/account/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa) |
| **Solana Devnet** | `soltum_vault` | [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://explorer.solana.com/address/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa?cluster=devnet) |

---

## Repo Architecture (for the devs who actually read code)

```text
soltum/
├── programs/
│   └── soltum-vault/  # LIVE Mainnet-Beta program (lib.rs, wots.rs, state.rs, pq_stark.rs)
├── apps/
│   └── web/           # SolTum OS UI (/wallet PWA, /cards, /explore, /dashboard, /docs)
├── docs/media/        # Brand graphics, motion explainers & launch assets
└── Anchor.toml        # Solana Mainnet & Devnet workspace config
```

---

## Run the Web App Locally (takes 10 seconds, zero drama)

```bash
npx wrangler pages dev apps/web
# -> http://localhost:8788
```

---

## Live on Pump.fun & Socials

<p align="center">
  <img src="https://raw.githubusercontent.com/SolTumLabs/soltum/main/docs/media/soltum-pumpfun-live.png" alt="SolTum Live on Pump.fun" width="100%" />
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/SolTumLabs/soltum/main/docs/media/soltum-quantum-shield.png" alt="SolTum Shield" width="75%" />
</p>

- **Website:** https://soltum.xyz
- **X (Twitter):** https://x.com/SoltumXYZ
- **Contact:** help.soltum@gmail.com

---

<p align="center">
  <em>Built by <strong>SolTum Labs</strong> — Quantum-proofing Solana before Q-Day turns your portfolio into a history lesson.</em>
</p>
