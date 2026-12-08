<p align="center">
  <img src="docs/media/soltum-banner-anim.gif" alt="SolTum — Quantum Safety Layer on Solana" width="100%" />
</p>

<h1 align="center">soltum</h1>

<p align="center">
  <strong>The Post-Quantum Privacy & Safety Layer on top of Solana.</strong><br/>
  Because leaving your Ed25519 public key raw on-chain in 2026 is basically leaving your house keys taped to the front door.
</p>

<p align="center">
  <a href="https://soltum.xyz"><strong>soltum.xyz</strong></a> ·
  <a href="https://soltum.xyz/scan"><strong>Quantum Scanner</strong></a> ·
  <a href="https://soltum.xyz/dashboard"><strong>Vault Dashboard</strong></a> ·
  <a href="https://soltum.xyz/explore"><strong>Explorer</strong></a> ·
  <a href="https://x.com/SoltumXYZ"><strong>X (@SoltumXYZ)</strong></a>
</p>

---

## Wait... why should I panic? (explained like you're 5)

Every time you click **"Approve"** on a normal Solana wallet, your **Ed25519 public key** gets stamped on-chain forever.

Right now, that's fine. When quantum computers scale up (hello Shor's algorithm), **any exposed public key can be reverse-engineered into your private key**. Not *"maybe"* — **math literally guarantees it**.

> *"Imagine waking up in 2028 and finding out a spicy cryogenic fridge speedran your seed phrase in 4 seconds."*  
> — Sleep-deprived crypto devs everywhere

<p align="center">
  <img src="docs/media/soltum-kinetic-motion.gif" alt="SolTum Quantum Panic & Safety Explainer" width="100%" />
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
  <img src="docs/media/soltum-vault-monolith.gif" alt="SolTum Quantum Vault Core" width="100%" />
</p>

---

## Live Devnet Deployment

We're shipping the chain layer in public while our engineering team iterates on the core protocol:

| Network | Program | Address |
|---|---|---|
| **Solana Mainnet-Beta** | `soltum_vault` (`programs/soltum-vault/`) | [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://solscan.io/account/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa) |
| **Solana Devnet** | `soltum_vault` | [`HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa`](https://explorer.solana.com/address/HK2ktex5kd1Nzfgp6iF7pt32KxXC6rW43CgNhBDE6rpa?cluster=devnet) |

---

## Repo Architecture (for the devs who actually read code)

```text
soltum/
├── programs/
│   ├── soltum-vault/  # LIVE Mainnet-Beta program (lib.rs, wots.rs, state.rs, pq_stark.rs)
│   └── soltum-devnet/ # Archived early Devnet prototype (unused on Mainnet)
├── apps/
│   ├── api/           # Cloudflare Worker + Durable Object edge backend
│   └── web/           # SolTum OS UI (/wallet PWA, /cards, /explore, /dashboard, /docs)
├── docs/media/        # Brand graphics, motion explainers & launch assets
└── Anchor.toml        # Solana workspace config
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
  <img src="docs/media/soltum-pumpfun-live.png" alt="SolTum Live on Pump.fun" width="100%" />
</p>

<p align="center">
  <img src="docs/media/soltum-quantum-shield.png" alt="SolTum Shield" width="75%" />
</p>

- **Website:** https://soltum.xyz
- **X (Twitter):** https://x.com/SoltumXYZ
- **Contact:** help.soltum@gmail.com

---

<p align="center">
  <em>Built by <strong>SolTum Labs</strong> — Quantum-proofing Solana before Q-Day turns your portfolio into a history lesson.</em>
</p>
