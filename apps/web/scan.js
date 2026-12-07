/**
 * SolTum Scan Report (/scan/:address)
 * - Option D full-width, low-box editorial layout
 * - Supports any Solana mainnet wallet, SolTum Vault PDA, Tx signature, or sample IDs
 */

function escapeHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function getAddressFromPath() {
  const parts = window.location.pathname.split("/").filter(Boolean);
  if (parts[0] === "scan" && parts[1]) {
    return decodeURIComponent(parts.slice(1).join("/"));
  }
  const params = new URLSearchParams(window.location.search);
  return params.get("q") || "BmNQQo2CUQPtAR2WUHqVFn8j3urYj7t4LEGMKRbM4jR3";
}

async function scanDirectSolanaRpc(q) {
  if (!/^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(q)) return null;
  const rpcs = [
    "https://solana-rpc.publicnode.com",
    "https://api.mainnet-beta.solana.com",
  ];
  for (const rpcUrl of rpcs) {
    try {
      const rpcCall = async (method, params) => {
        const res = await fetch(rpcUrl, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }),
        });
        if (!res.ok) throw new Error("RPC failed");
        const j = await res.json();
        return j.result;
      };
      const [acct, sigs] = await Promise.all([
        rpcCall("getAccountInfo", [q, { encoding: "base64" }]),
        rpcCall("getSignaturesForAddress", [q, { limit: 10 }]),
      ]);
      const val = acct?.value || null;
      const lamports = val?.lamports ?? 0;
      const sigList = Array.isArray(sigs) ? sigs : [];
      const exposed = sigList.length > 0;
      const owner = val?.owner || "11111111111111111111111111111111";
      return {
        address: q,
        isValidAddress: true,
        accountType: val?.executable
          ? "PROGRAM"
          : owner === "11111111111111111111111111111111"
          ? "SYSTEM_WALLET"
          : "PDA_OR_TOKEN_ACCOUNT",
        owner,
        solBalance: `${(lamports / 1e9).toFixed(6)} SOL`,
        lamports,
        exposedOnChain: exposed,
        riskLevel: exposed ? "CRITICAL" : "MODERATE",
        outboundSignatureCount: sigList.length,
        recentSignatures: sigList.slice(0, 8).map((s) => ({
          signature: s.signature,
          slot: s.slot,
          err: s.err,
          blockTime: s.blockTime,
        })),
        recommendation: exposed
          ? `Found ${sigList.length} on-chain signature(s) and ${(lamports / 1e9).toFixed(4)} SOL — Ed25519 pubkey is exposed.`
          : "Zero recent signatures found, but standard Ed25519 will expose its public key on first outbound spend.",
        source: `direct-rpc (${new URL(rpcUrl).hostname})`,
        checkedAt: new Date().toISOString(),
      };
    } catch {
      // try next RPC
    }
  }
  return null;
}

function buildModelFromScan(r) {
  const safe = r.riskLevel === "QUANTUM_SAFE";
  const exposed = r.exposedOnChain || r.riskLevel === "CRITICAL";
  const sigCount = r.outboundSignatureCount ?? (r.recentSignatures ? r.recentSignatures.length : 0);
  const sigRows = (r.recentSignatures || []).map((s) => ({
    badge: s.err ? "FAILED" : "ED25519 TX",
    sig: s.signature,
    detail: `Slot ${s.slot ?? "—"} · ${s.blockTime ? new Date(s.blockTime * 1000).toLocaleString() : "Confirmed"}`,
    status: s.err ? "ERR" : "EXPOSED",
  }));

  return {
    address: r.address,
    isSafe: safe,
    statusPill: safe ? "QUANTUM SAFE · SHIELDED" : exposed ? "ED25519 EXPOSED · PUBLIC" : "STANDARD ED25519",
    scoreText: safe ? "PRIVACY 98/100 · QUANTUM SAFE" : exposed ? "PRIVACY 18/100 · PUBKEY EXPOSED" : "PRIVACY 42/100 · UNSPENT ED25519",
    title: safe
      ? "Protected by SolTum Quantum Vault."
      : exposed
      ? "Public key exposed on Solana."
      : "Unspent today, still Ed25519.",
    summary: safe
      ? "Holdings stay locked behind one-time Keccak WOTS+ hash checks. Zero Ed25519 spend keys are exposed on-chain."
      : exposed
      ? "This wallet uses standard Ed25519 signatures whose public key is already visible in on-chain history — vulnerable to harvest-now-decrypt-later attacks."
      : r.recommendation || "Move long-term SOL into a SolTum Quantum Vault PDA before signing outbound transactions.",
    ctaLabel: safe ? "Open Vault ↗" : "Protect in Vault ↗",
    privacy: [
      ["Key Rotation", safe ? "512 One-Time Leaves" : "0 (Static Pubkey)", safe ? "Each spend burns a single WOTS+ leaf." : "Same Ed25519 pubkey reused across every tx."],
      ["PDA Shield", safe ? "Shielded Commitment" : r.solBalance || "Public Balance", safe ? "Holdings & caps verified without raw exposure." : "Exact SOL balance & counterparties visible on Solscan."],
      ["Relayer Privacy", safe ? "0-Gas Fuel Tank" : `${sigCount} Recent Tx`, safe ? "Gas paid by relayer, unlinking signer identity." : `Checked via ${r.source || "solana-mainnet-rpc"}.`],
    ],
    pq: [
      ["Signature Scheme", safe ? "WOTS+ Keccak-256" : "Ed25519 (ECC)", safe ? "Hash-based post-quantum signature." : "Elliptic-curve signature broken by Shor's algorithm."],
      ["Shor Resistance", safe ? "Post-Quantum Safe" : "Vulnerable", safe ? "No curve discrete log to invert." : "Exposed pubkey can be derived once quantum matures."],
      ["Packet & CU Budget", safe ? "1,090 B · 34,870 CU" : "64 B · Standard", safe ? "Fits single Solana MTU packet (1,232 B)." : "Fast today, zero post-quantum protection."],
    ],
    flow: [
      ["1. Signer", safe ? "WOTS+ Leaf Key" : "Ed25519 Keypair", safe ? "Single-use hash chain" : `Account: ${r.accountType || "SYSTEM_WALLET"}`],
      ["2. Hash / Shield", safe ? "Keccak-256 Merkle Proof" : "Public Ledger Tx", safe ? "Verified on-chain in 34,870 CU" : `${sigCount} sig(s) via ${r.source || "RPC"}`],
      ["3. On-Chain State", safe ? "Shielded Vault PDA" : "Exposed History", safe ? "Balance & limits protected" : "Visible on Solscan & RPC"],
    ],
    compareLeftPill: safe ? "SHIELDED" : "EXPOSED",
    compareLeft: [
      ["Signature", safe ? "WOTS+ Keccak-256" : "Ed25519 (Exposed)"],
      ["SOL Balance", r.solBalance || "Public on-chain"],
      ["Key Reuse", safe ? "Single-use (512 leaves)" : "Static forever"],
      ["Panic Lockdown", safe ? "Break-glass ready" : "Not available"],
    ],
    compareRight: [
      ["Signature", "WOTS+ Keccak-256 (34,870 CU)"],
      ["Balance Visibility", "Shielded PDA + 0-Gas Notes"],
      ["Key Reuse", "512 One-Time Hash Leaves"],
      ["Panic Lockdown", "Instant Freeze + Caps"],
    ],
    activity: sigRows,
    raw: r,
  };
}

function buildModelFromExplorer(d, fallbackAddr) {
  if (d.kind === "vault" && d.vault) {
    const v = d.vault;
    const events = (d.events || []).map((ev) => ({
      badge: ev.securityBadge || ev.type,
      sig: ev.vaultPda || v.vaultPda,
      detail: ev.summary || "Vault event",
      status: ev.amountDisplay || new Date(ev.timestamp).toLocaleTimeString(),
    }));
    const bal = typeof v.vaultBalanceSol === "number" ? v.vaultBalanceSol.toFixed(2) : "0.00";
    const solscanState = !v.balanceHiddenOnSolscan
      ? `${bal} SOL · PUBLIC`
      : v.privacyTransport === "OMNIBUS_STEALTH_SWEEP"
      ? "0.00 SOL · SWEPT TO POOL"
      : "ENCRYPTED · PARSE ERR";
    return {
      address: v.vaultPda,
      isSafe: true,
      statusPill: v.isFrozen ? "2-OF-2 FROZEN · L1 LOCKED" : "QUANTUM SAFE · SHIELDED",
      scoreText: v.balanceHiddenOnSolscan
        ? `PRIVACY 98/100 · SOLSCAN: ${solscanState}`
        : `PRIVACY 72/100 · PUBLIC FLEX (${bal} SOL)`,
      title: v.isFrozen ? "SolTum Vault Locked at L1." : "SolTum Quantum Vault PDA.",
      summary: v.isFrozen
        ? `2-of-2 Freeze is ACTIVE. Even with leaked Key 1, direct validator transfers, swaps, and burns FAIL (0 SOL drained). Solscan sees: ${solscanState}.`
        : `Solscan sees: ${solscanState}. Main holdings stay capped (${v.globalMaxPerTxSol} SOL max/tx, ${v.dailyLimitSol} SOL/day) across ${(d.sessions || []).length} isolated session(s).`,
      ctaLabel: "Open Vault ↗",
      privacy: [
        ["Solscan & Maestro", solscanState, v.balanceHiddenOnSolscan ? "Bots & Solscan cannot read real holdings." : "Public flex mode ON — balance visible on Solscan."],
        ["Key Rotation", "512 WOTS+ Leaves", `Merkle root ${(v.wotsMerkleRootHex || "").slice(0, 14)}… anchored.`],
        ["Relayer Privacy", "0-Gas Fuel Tank", `${(d.sessions || []).length} isolated app session(s) active.`],
      ],
      pq: [
        ["Signature Scheme", v.requireWotsWithdraw ? "WOTS+ Mandatory" : "Hybrid Guard", "Keccak-256 hash-based verification."],
        ["2-of-2 Freeze Lock", v.isFrozen ? "L1 REJECT ACTIVE" : "ARMED", v.isFrozen ? "Direct validator txs fail even if Key 1 leaks." : "Toggle Freeze ON to block all L1 co-signing."],
        ["Shor Resistance", "Post-Quantum Safe", "Zero Ed25519 spend key exposure."],
      ],
      flow: [
        ["1. Signer", "Key 1 + WOTS+", v.isFrozen ? "Key 1 alone fails at L1" : "Merkle leaf #0–#511"],
        ["2. Hash / Shield", v.balanceHiddenOnSolscan ? "Token-2022 / Stealth" : "Public Flex PDA", solscanState],
        ["3. On-Chain State", "SolTum Vault PDA", v.isFrozen ? "Frozen · 0 SOL drainable" : "Active & Shielded"],
      ],
      compareLeftPill: v.isFrozen ? "L1 FROZEN" : "VAULT PDA",
      compareLeft: [
        ["Solscan View", solscanState],
        ["Validator Leak Lock", v.isFrozen ? "2-of-2 Blocked (0x1)" : "Freeze Ready"],
        ["Per-Tx / Daily Cap", `${v.globalMaxPerTxSol} / ${v.dailyLimitSol} SOL`],
        ["Active Sessions", String((d.sessions || []).length)],
      ],
      compareRight: [
        ["Signature", "WOTS+ Keccak-256 (34,870 CU)"],
        ["Balance Visibility", "Shielded PDA + 0-Gas Notes"],
        ["Key Reuse", "512 One-Time Hash Leaves"],
        ["Panic Lockdown", "Instant Freeze + Caps"],
      ],
      activity: events,
      raw: d,
    };
  }

  const events = (d.events || []).map((ev) => ({
    badge: ev.securityBadge || ev.type,
    sig: ev.vaultPda || fallbackAddr,
    detail: ev.summary || "Shielded event",
    status: ev.amountDisplay || "VERIFIED",
  }));

  return {
    address: fallbackAddr,
    isSafe: true,
    statusPill: "SHIELDED · SOLTUM",
    scoreText: "PRIVACY 95/100 · POLICY GUARDED",
    title: "Verified in SolTum Explorer.",
    summary: `Matched ${events.length} shielded record(s) in the SolTum execution log.`,
    ctaLabel: "Open Dashboard ↗",
    privacy: [
      ["Key Rotation", "WOTS+ Guarded", "Session keys capped & isolated."],
      ["PDA Shield", "Shielded State", "Verified via SolTum proof log."],
      ["Relayer Privacy", "0-Gas Relayer", "Unlinked fee payer."],
    ],
    pq: [
      ["Signature Scheme", "WOTS+ Keccak-256", "Post-quantum hash signature."],
      ["Shor Resistance", "Post-Quantum Safe", "Zero exposed spend key."],
      ["Packet Budget", "1,090 B · 34,870 CU", "Fits single Solana MTU."],
    ],
    flow: [
      ["1. Signer", "Session / WOTS+", "Policy checked"],
      ["2. Hash / Shield", "SolTum Guard", "Proof verified"],
      ["3. On-Chain State", "Shielded PDA", "Recorded in live feed"],
    ],
    compareLeftPill: "MATCHED",
    compareLeft: [
      ["Query", fallbackAddr],
      ["Matched Events", String(events.length)],
      ["Guard Status", "Active"],
      ["Privacy Mode", "Shielded"],
    ],
    compareRight: [
      ["Signature", "WOTS+ Keccak-256 (34,870 CU)"],
      ["Balance Visibility", "Shielded PDA + 0-Gas Notes"],
      ["Key Reuse", "512 One-Time Hash Leaves"],
      ["Panic Lockdown", "Instant Freeze + Caps"],
    ],
    activity: events,
    raw: d,
  };
}

let currentModel = null;
let currentTab = "privacy";

function renderTabContent() {
  if (!currentModel) return;
  const host = document.getElementById("tab-content");
  if (currentTab === "activity") {
    if (!currentModel.activity.length) {
      host.innerHTML = `<div class="activity-list"><div class="activity-row"><span class="mono-pill is-white">NO RECENT TX</span><span>No recent signatures returned for this address.</span><span class="act-meta">—</span><span class="act-meta">MAINNET</span></div></div>`;
      return;
    }
    host.innerHTML = `<div class="activity-list">${currentModel.activity
      .map(
        (row) => `
      <div class="activity-row">
        <div><span class="mono-pill">${escapeHtml(row.badge)}</span></div>
        <span class="act-sig">${escapeHtml(row.sig)}</span>
        <span>${escapeHtml(row.detail)}</span>
        <span class="act-meta">${escapeHtml(row.status)}</span>
      </div>`
      )
      .join("")}</div>`;
    return;
  }

  const cols = currentTab === "pq" ? currentModel.pq : currentModel.privacy;
  host.innerHTML = `<div class="metrics-strip">${cols
    .map(
      ([k, v, desc]) => `
    <div class="metric-col">
      <div class="metric-k">${escapeHtml(k)}</div>
      <div class="metric-v">${escapeHtml(v)}</div>
      <div class="metric-desc">${escapeHtml(desc)}</div>
    </div>`
    )
    .join("")}</div>`;
}

function renderModel(m) {
  currentModel = m;
  document.title = `SolTum Scan — ${m.address.slice(0, 12)}…`;

  const pill = document.getElementById("verdict-pill");
  pill.textContent = m.statusPill;
  pill.className = m.isSafe ? "mono-pill" : "mono-pill is-white";

  document.getElementById("verdict-addr").textContent = m.address;
  document.getElementById("verdict-title").textContent = m.title;
  document.getElementById("verdict-summary").textContent = m.summary;
  document.getElementById("primary-cta").textContent = m.ctaLabel;
  document.getElementById("score-inline").textContent = m.scoreText;

  document.getElementById("flow-row").innerHTML = m.flow
    .map(
      ([k, v, sub], i) => `
    <div class="flow-step">
      <div class="flow-step-k">${escapeHtml(k)}</div>
      <div class="flow-step-v">${escapeHtml(v)}</div>
      <div class="flow-step-sub">${escapeHtml(sub)}</div>
    </div>${i < 2 ? '<div class="flow-arrow">→</div>' : ""}`
    )
    .join("");

  document.getElementById("compare-left-pill").textContent = m.compareLeftPill;
  document.getElementById("compare-left").innerHTML = m.compareLeft
    .map(([k, v]) => `<li><span>${escapeHtml(k)}</span><code>${escapeHtml(v)}</code></li>`)
    .join("");
  document.getElementById("compare-right").innerHTML = m.compareRight
    .map(([k, v]) => `<li><span>${escapeHtml(k)}</span><code>${escapeHtml(v)}</code></li>`)
    .join("");

  document.getElementById("raw-json-pre").textContent = JSON.stringify(m.raw, null, 2);
  renderTabContent();
}

async function runScan(q) {
  const input = document.getElementById("scan-search-input");
  if (input) input.value = q;
  document.getElementById("verdict-addr").textContent = q;

  try {
    if (q === "demo-vault" || q === "demo") {
      let localOwner = null;
      try {
        localOwner = JSON.parse(localStorage.getItem("soltum_owner_jwk_v1") || "null")?.pubB58 || null;
      } catch {}
      if (localOwner) {
        const exRes = await fetch(`/api/explorer/search?q=${encodeURIComponent(localOwner)}`);
        const exData = exRes.ok ? await exRes.json() : {};
        if (exData.kind === "vault") {
          renderModel(buildModelFromExplorer(exData, exData.vault?.vaultPda || localOwner));
          return;
        }
      }
      const liveMainnet = await scanDirectSolanaRpc("So11111111111111111111111111111111111111112");
      if (liveMainnet) {
        renderModel(buildModelFromScan(liveMainnet));
        return;
      }
      const scanRes = await fetch("/api/scan/So11111111111111111111111111111111111111112");
      renderModel(buildModelFromScan(await scanRes.json()));
      return;
    }

    if (q === "STEALTH_SWAP") {
      const feedRes = await fetch("/api/explorer/feed?limit=25");
      const feedData = feedRes.ok ? await feedRes.json() : { events: [] };
      const shielded = (feedData.events || []).filter(
        (ev) => ev.vaultPda === "SHIELDED" || ev.type === "VAULT_TRANSFER" || (ev.securityBadge || "").includes("WOTS")
      );
      if (shielded.length) {
        renderModel(buildModelFromExplorer({ kind: "events", events: shielded }, "SHIELDED · CAPPED SWAP"));
        return;
      }
      const liveMainnet = await scanDirectSolanaRpc("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");
      if (liveMainnet) {
        renderModel(buildModelFromScan(liveMainnet));
        return;
      }
    }

    const exRes = await fetch(`/api/explorer/search?q=${encodeURIComponent(q)}`);
    if (exRes.ok) {
      const exData = await exRes.json();
      if (exData.kind === "vault" || exData.kind === "session" || exData.kind === "note" || (exData.events && exData.events.length > 0)) {
        renderModel(buildModelFromExplorer(exData, q));
        return;
      }
    }

    const directResult = await scanDirectSolanaRpc(q);
    if (directResult) {
      renderModel(buildModelFromScan(directResult));
      return;
    }

    const scanRes = await fetch(`/api/scan/${encodeURIComponent(q)}`);
    const scanData = await scanRes.json();
    renderModel(buildModelFromScan(scanData));
  } catch {
    document.getElementById("verdict-title").textContent = "Unable to load scan.";
    document.getElementById("verdict-summary").textContent = "Check that Solana RPC or the local SolTum API is reachable.";
  }
}

document.getElementById("scan-search-form").addEventListener("submit", (e) => {
  e.preventDefault();
  const next = (document.getElementById("scan-search-input").value || "").trim();
  if (next) window.location.href = `/scan/${encodeURIComponent(next)}`;
});

document.querySelectorAll(".tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    currentTab = btn.dataset.tab;
    document.querySelectorAll(".tab-btn").forEach((b) => b.classList.toggle("is-active", b === btn));
    renderTabContent();
  });
});

document.getElementById("raw-toggle-btn").addEventListener("click", () => {
  const pre = document.getElementById("raw-json-pre");
  const open = pre.classList.toggle("is-open");
  document.getElementById("raw-toggle-btn").textContent = open ? "Hide Raw Proof JSON" : "View Raw Proof JSON";
});

document.getElementById("copy-addr-btn").addEventListener("click", async () => {
  if (!currentModel) return;
  await navigator.clipboard?.writeText(currentModel.address).catch(() => {});
  const b = document.getElementById("copy-addr-btn");
  b.textContent = "Copied";
  setTimeout(() => (b.textContent = "Copy Address"), 1200);
});

document.getElementById("copy-report-btn").addEventListener("click", async () => {
  if (!currentModel) return;
  const text = `${currentModel.statusPill} | ${currentModel.address} | ${currentModel.title} — ${currentModel.summary}`;
  await navigator.clipboard?.writeText(text).catch(() => {});
  const b = document.getElementById("copy-report-btn");
  b.textContent = "Report Copied";
  setTimeout(() => (b.textContent = "Copy Report"), 1200);
});

runScan(getAddressFromPath());
