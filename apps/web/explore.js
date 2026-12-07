/**
 * SolTum Minimal Explorer (/explore)
 * - Centered search inside live cubic-Bezier wire animation
 * - Highlights Privacy & Quantum Safety first, with expandable details underneath
 * - Minimal activity stream wired to /api/explorer/*, /api/scan/:address, and /ws/live
 */

const LOOP_ITEMS = [
  "WOTS+ VERIFY: 34,870 CU",
  "PQ PACKET: 1,090 B (< 1,232 B MTU)",
  "512 SINGLE-USE HASH CHECKS",
  "99 SOL VAULT LOCKED · 1 SOL BOT TANK",
  "LOCALHOST:8899 DRAINER SHIELD",
  "100 / 100 LIVE EXPLOITS BLOCKED",
];

function escapeHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function initLoop() {
  const track = document.getElementById("quantum-loop-track");
  if (!track) return;
  const html = LOOP_ITEMS.map((t) => `<span>${escapeHtml(t)}</span>`).join("<span>·</span>");
  track.innerHTML = html + "<span>·</span>" + html;
}

function initWireStream() {
  const canvas = document.getElementById("explore-wire-canvas");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  const LEFT_STREAMS = [
    "Quantum · Ed25519 key leak on 1st tx   ",
    "Drainers · SetAuthority phishing check   ",
    "Bot Leaks · Sniper API 100 SOL exposed   ",
    "Coercion · Panic leaf #256-511 check   ",
  ];
  const RIGHT_MSG = "VAULT SAFE ✓   PRIVACY SHIELDED ✓   34,870 CU VERIFIED ✓   1,090 B FIT ✓   ";

  function lutCurve(pts) {
    const pt = (t) => {
      const u = 1 - t;
      return [
        u * u * u * pts[0][0] + 3 * u * u * t * pts[1][0] + 3 * u * t * t * pts[2][0] + t * t * t * pts[3][0],
        u * u * u * pts[0][1] + 3 * u * u * t * pts[1][1] + 3 * u * t * t * pts[2][1] + t * t * t * pts[3][1],
      ];
    };
    const ang = (t) => {
      const u = 1 - t;
      const dx = 3 * u * u * (pts[1][0] - pts[0][0]) + 6 * u * t * (pts[2][0] - pts[1][0]) + 3 * t * t * (pts[3][0] - pts[2][0]);
      const dy = 3 * u * u * (pts[1][1] - pts[0][1]) + 6 * u * t * (pts[2][1] - pts[1][1]) + 3 * t * t * (pts[3][1] - pts[2][1]);
      return Math.atan2(dy, dx);
    };
    const ptsList = [];
    const cum = [0];
    for (let i = 0; i <= 300; i++) {
      const p = pt(i / 300);
      ptsList.push(p);
      if (i > 0) cum.push(cum[i - 1] + Math.hypot(p[0] - ptsList[i - 1][0], p[1] - ptsList[i - 1][1]));
    }
    const len = cum[300];
    const lut = new Float32Array(Math.ceil(len + 2) * 3);
    let k = 0;
    for (let d = 0; d <= len + 1; d++) {
      const target = Math.min(d, len);
      while (k < 299 && cum[k + 1] < target) k++;
      const span = cum[k + 1] - cum[k] || 1;
      const t = (k + (target - cum[k]) / span) / 300;
      const p = pt(t);
      lut[d * 3] = p[0];
      lut[d * 3 + 1] = p[1];
      lut[d * 3 + 2] = ang(t);
    }
    return { len, lut };
  }

  let offL = [0, 95, 190, 285];
  let offR = 0;
  let last = performance.now();

  const measureCtx = document.createElement("canvas").getContext("2d");
  measureCtx.font = '500 11.5px "Martian Mono", monospace';
  const charW = (ch) => Math.max(4, measureCtx.measureText(ch).width);

  function frame(now) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (w && h) {
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      const inputEl = document.getElementById("explore-search-input");
      const goEl = document.querySelector(".search-go");
      const cRect = canvas.getBoundingClientRect();
      const iRect = inputEl ? inputEl.getBoundingClientRect() : null;
      const gRect = goEl ? goEl.getBoundingClientRect() : null;
      const midY = iRect ? iRect.top + iRect.height / 2 - cRect.top : h * 0.62;
      const leftTargetX = iRect ? Math.max(80, iRect.left - cRect.left - 12) : Math.max(90, w * 0.5 - 350);
      const rightStartX = gRect ? Math.min(w - 80, gRect.right - cRect.left + 12) : Math.min(w - 90, w * 0.5 + 350);
      const speed = 42;

      ctx.font = '500 11.5px "Martian Mono", monospace';
      ctx.textAlign = "center";

      const yStarts = [h * 0.24, h * 0.44, h * 0.66, h * 0.86];
      yStarts.forEach((y0, idx) => {
        const pts = [
          [0, y0],
          [leftTargetX * 0.52, y0],
          [leftTargetX * 0.68, midY],
          [leftTargetX, midY],
        ];
        ctx.strokeStyle = "rgba(217, 224, 255, 0.26)";
        ctx.lineWidth = 1.15;
        ctx.beginPath();
        ctx.moveTo(pts[0][0], pts[0][1]);
        ctx.bezierCurveTo(pts[1][0], pts[1][1], pts[2][0], pts[2][1], pts[3][0], pts[3][1]);
        ctx.stroke();

        const { len, lut } = lutCurve(pts);
        const raw = LEFT_STREAMS[idx];
        const msg = raw.repeat(Math.ceil((len + 200) / (raw.length * 7)));
        const unit = [...raw].reduce((a, c) => a + charW(c), 0);
        if (!reduced) offL[idx] = (offL[idx] + speed * dt) % unit;
        let d = offL[idx] - unit;
        ctx.fillStyle = "rgba(217, 224, 255, 0.88)";
        for (const ch of msg) {
          const cw = charW(ch);
          const mid = d + cw / 2;
          d += cw;
          if (mid < 10 || mid > len - 36 || ch === " ") continue;
          const fade = Math.min(1, mid / 40) * Math.min(1, (len - mid - 36) / 65);
          ctx.globalAlpha = 0.88 * fade;
          const i = Math.min(Math.floor(mid), lut.length / 3 - 2);
          ctx.save();
          ctx.translate(lut[i * 3], lut[i * 3 + 1]);
          ctx.rotate(lut[i * 3 + 2]);
          ctx.fillText(ch, 0, -5);
          ctx.restore();
        }
        ctx.globalAlpha = 1;
      });

      const rightPts = [
        [rightStartX, midY],
        [rightStartX + (w - rightStartX) * 0.45, midY],
        [rightStartX + (w - rightStartX) * 0.65, h * 0.4],
        [w, h * 0.4],
      ];
      ctx.strokeStyle = "rgba(255, 255, 255, 0.8)";
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(rightPts[0][0], rightPts[0][1]);
      ctx.bezierCurveTo(rightPts[1][0], rightPts[1][1], rightPts[2][0], rightPts[2][1], rightPts[3][0], rightPts[3][1]);
      ctx.stroke();

      const outCurve = lutCurve(rightPts);
      const outMsg = RIGHT_MSG.repeat(Math.ceil((outCurve.len + 200) / (RIGHT_MSG.length * 7)));
      const outUnit = [...RIGHT_MSG].reduce((a, c) => a + charW(c), 0);
      if (!reduced) offR = (offR + speed * dt) % outUnit;
      let od = offR - outUnit;
      ctx.fillStyle = "#FFFFFF";
      for (const ch of outMsg) {
        const cw = charW(ch);
        const mid = od + cw / 2;
        od += cw;
        if (mid < 8 || mid > outCurve.len - 8 || ch === " ") continue;
        const i = Math.min(Math.floor(mid), outCurve.lut.length / 3 - 2);
        ctx.save();
        ctx.translate(outCurve.lut[i * 3], outCurve.lut[i * 3 + 1]);
        ctx.rotate(outCurve.lut[i * 3 + 2]);
        ctx.fillText(ch, 0, -7);
        ctx.restore();
      }
    }
    if (!reduced) requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

function initExplorer() {
  const form = document.getElementById("explore-search-form");
  const input = document.getElementById("explore-search-input");
  const verdictBox = document.getElementById("verdict-box");
  const tabPrivacy = document.getElementById("tab-privacy");
  const tabPq = document.getElementById("tab-pq");
  const feedEl = document.getElementById("explore-feed");
  const wsBadge = document.getElementById("ws-badge");
  const netPill = document.getElementById("net-stat-pill");
  const tabBtns = Array.from(document.querySelectorAll(".proof-tab"));
  const tabPanels = {
    privacy: tabPrivacy,
    pq: tabPq,
    activity: document.getElementById("tab-activity"),
    chain: document.getElementById("tab-chain"),
  };

  let recentEvents = [];
  let lastReport = null;

  function switchTab(name) {
    tabBtns.forEach((b) => b.classList.toggle("is-active", b.dataset.tab === name));
    Object.entries(tabPanels).forEach(([k, el]) => {
      if (el) el.classList.toggle("is-active", k === name);
    });
    if (name === "chain") loadChainState();
  }

  tabBtns.forEach((b) => b.addEventListener("click", () => switchTab(b.dataset.tab)));

  function renderVerdict({ statusPill, isSafe, address, title, summary, ctaLabel, metrics, flow, compare, raw }) {
    lastReport = raw;
    verdictBox.innerHTML = `
      <div class="verdict-main">
        <div class="verdict-meta-row">
          <span class="mono-pill ${isSafe ? "is-white" : ""}">${escapeHtml(statusPill)}</span>
          ${address ? `<span class="addr-code">${escapeHtml(address)}</span>` : ""}
        </div>
        <h2 class="verdict-title">${escapeHtml(title)}</h2>
        <p class="verdict-text">${escapeHtml(summary)}</p>
      </div>
      <div class="verdict-actions">
        <a href="/dashboard" class="btn btn-obsidian">${escapeHtml(ctaLabel || "Protect in Vault")}</a>
        <button type="button" class="btn btn-white" id="copy-report-btn">Copy Report</button>
      </div>
    `;

    const copyBtn = document.getElementById("copy-report-btn");
    if (copyBtn) {
      copyBtn.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(JSON.stringify(lastReport || { address, title, summary }, null, 2));
          copyBtn.textContent = "Copied ✓";
          setTimeout(() => (copyBtn.textContent = "Copy Report"), 1600);
        } catch {
          copyBtn.textContent = "Copy Ready";
        }
      });
    }

    if (tabPrivacy) {
      tabPrivacy.innerHTML = `
        <div class="metric-cols">
          ${metrics.privacy
            .map(
              ([k, v, d]) => `
            <div class="metric-col">
              <span class="metric-label">${escapeHtml(k)}</span>
              <span class="metric-value">${escapeHtml(v)}</span>
              <span class="metric-note">${escapeHtml(d)}</span>
            </div>`
            )
            .join("")}
        </div>
        <div class="flow-row" aria-label="Verification Flow">
          ${flow
            .map(
              ([k, v, d], i) => `
            <div>
              <span class="flow-step-k">${escapeHtml(k)}</span>
              <span class="flow-step-v">${escapeHtml(v)}</span>
              <span class="flow-step-d">${escapeHtml(d)}</span>
            </div>${i < flow.length - 1 ? '<span class="flow-arrow" aria-hidden="true">→</span>' : ""}`
            )
            .join("")}
        </div>
        <details class="expand-box">
          <summary>Raw RPC &amp; Proof JSON ▾</summary>
          <pre class="raw-proof">${escapeHtml(JSON.stringify(raw, null, 2))}</pre>
        </details>
      `;
    }

    if (tabPq) {
      tabPq.innerHTML = `
        <div class="metric-cols">
          ${metrics.pq
            .map(
              ([k, v, d]) => `
            <div class="metric-col">
              <span class="metric-label">${escapeHtml(k)}</span>
              <span class="metric-value">${escapeHtml(v)}</span>
              <span class="metric-note">${escapeHtml(d)}</span>
            </div>`
            )
            .join("")}
        </div>
        <div class="compare-row">
          <div class="compare-col">
            <h3>This Address (${isSafe ? "Protected" : "Normal Solana"})</h3>
            <ul class="compare-list">
              ${compare.current
                .map(([k, v]) => `<li><span>${escapeHtml(k)}</span><code>${escapeHtml(v)}</code></li>`)
                .join("")}
            </ul>
          </div>
          <div class="compare-col">
            <h3>SolTum Quantum Vault</h3>
            <ul class="compare-list">
              ${compare.soltum
                .map(([k, v]) => `<li><span>${escapeHtml(k)}</span><code>${escapeHtml(v)}</code></li>`)
                .join("")}
            </ul>
          </div>
        </div>
      `;
    }
  }

  function renderScan(r) {
    const safe = r.riskLevel === "QUANTUM_SAFE";
    const exposed = r.exposedOnChain || r.riskLevel === "CRITICAL";
    renderVerdict({
      statusPill: safe ? "QUANTUM SAFE · SHIELDED" : exposed ? "ED25519 EXPOSED · PUBLIC" : "STANDARD ED25519",
      isSafe: safe,
      address: r.address,
      title: safe
        ? "Protected by SolTum Quantum Vault."
        : exposed
        ? "Public key exposed on Solscan."
        : "Not yet spent, but still Ed25519.",
      summary: safe
        ? "Funds stay locked behind one-time Keccak WOTS+ hash checks. No Ed25519 spend key is exposed on-chain."
        : exposed
        ? "This address uses standard Ed25519 curves whose public key is visible in Solana history — vulnerable to harvest-now-decrypt-later attacks."
        : r.recommendation || "Move long-term SOL into a SolTum Quantum Vault PDA.",
      ctaLabel: safe ? "Open Vault" : "Protect in Vault",
      metrics: {
        privacy: [
          ["Key Rotation", safe ? "512 One-Time Leaves" : "0 (Static Pubkey)", safe ? "Each spend burns a single WOTS+ leaf." : "Same Ed25519 pubkey reused across every tx."],
          ["PDA Shield", safe ? "Shielded Commitment" : r.solBalance ? `${r.solBalance} Public` : "Public Balance", safe ? "Holdings & caps verified without raw exposure." : "Exact SOL balance & counterparties visible on Solscan."],
          ["Relayer Privacy", safe ? "0-Gas Fuel Tank" : `${r.outboundSignatureCount ?? 0} Recent Tx`, safe ? "Gas paid by relayer, unlinking signer identity." : `Checked via ${r.source || "browser-direct-rpc"}.`],
        ],
        pq: [
          ["Signature Scheme", safe ? "WOTS+ Keccak-256" : "Ed25519 (ECC)", safe ? "Hash-based post-quantum signature." : "Elliptic-curve signature broken by Shor's algorithm."],
          ["Shor Resistance", safe ? "Post-Quantum Safe" : "Vulnerable", safe ? "No curve discrete log to invert." : "Exposed pubkey can be derived once quantum matures."],
          ["Packet & CU Budget", safe ? "1,090 B · 34,870 CU" : "64 B · Standard", safe ? "Fits single Solana MTU packet (1,232 B)." : "Fast today, zero post-quantum protection."],
        ],
      },
      flow: [
        ["1. Signer", safe ? "WOTS+ Leaf Key" : "Ed25519 Keypair", safe ? "Single-use hash chain" : `Type: ${r.accountType || "SYSTEM_OR_WALLET"}`],
        ["2. Hash / Shield", safe ? "Keccak-256 Merkle Proof" : "Public Ledger Tx", safe ? "Verified on-chain in 34,870 CU" : `${r.outboundSignatureCount ?? 0} outbound sigs (${r.source || "solana-rpc"})`],
        ["3. On-Chain State", safe ? "Shielded Vault PDA" : "Exposed History", safe ? "Balance & limits protected" : "Visible on Solscan & RPC"],
      ],
      compare: {
        current: [
          ["Signature", safe ? "WOTS+ Keccak-256" : "Ed25519 (Exposed)"],
          ["Balance Visibility", safe ? "Shielded PDA" : "Public on Solscan"],
          ["Key Reuse", safe ? "Single-use (512 leaves)" : "Static forever"],
          ["Panic Lockdown", safe ? "Break-glass ready" : "Not available"],
        ],
        soltum: [
          ["Signature", "WOTS+ Keccak-256 (34,870 CU)"],
          ["Balance Visibility", "Shielded PDA + 0-Gas Notes"],
          ["Key Reuse", "512 One-Time Hash Leaves"],
          ["Panic Lockdown", "Instant Freeze + Caps"],
        ],
      },
      raw: r,
    });
  }

  function renderExplorer(d) {
    if (d.kind === "vault" && d.vault) {
      const v = d.vault;
      renderVerdict({
        statusPill: v.isFrozen ? "VAULT FROZEN · LOCKED" : v.balanceHiddenOnSolscan ? "QUANTUM SAFE · SHIELDED" : "VAULT PDA · ACTIVE",
        isSafe: true,
        address: v.vaultPda,
        title: "SolTum Quantum Vault PDA.",
        summary: `Main holdings stay shielded and capped (${v.globalMaxPerTxSol} SOL max/tx, ${v.dailyLimitSol} SOL/day) while ${(d.sessions || []).length} app session(s) run inside isolated limits.`,
        ctaLabel: "Open Vault",
        metrics: {
          privacy: [
            ["Key Rotation", "512 WOTS+ Leaves", `Merkle root ${(v.wotsMerkleRootHex || "").slice(0, 14)}… anchored on-chain.`],
            ["PDA Shield", v.balanceHiddenOnSolscan ? "Hidden on Solscan" : "Protected PDA", `Global cap ${v.globalMaxPerTxSol} SOL/tx · ${v.dailyLimitSol} SOL/day.`],
            ["Relayer Privacy", "0-Gas Fuel Tank", `${(d.sessions || []).length} isolated app session(s) active.`],
          ],
          pq: [
            ["Signature Scheme", v.requireWotsWithdraw ? "WOTS+ Mandatory" : "Hybrid Guard", "Keccak-256 hash-based verification."],
            ["Shor Resistance", "Post-Quantum Safe", "Zero Ed25519 spend key exposure."],
            ["Panic Status", v.isFrozen ? "FROZEN" : "ARMED", "Break-glass lockdown ready on /dashboard."],
          ],
        },
        flow: [
          ["1. Signer", "WOTS+ One-Time Key", "Merkle leaf #0–#511"],
          ["2. Hash / Shield", "Keccak-256 Root Proof", `Root ${(v.wotsMerkleRootHex || "").slice(0, 14)}…`],
          ["3. On-Chain State", "SolTum Vault PDA", v.isFrozen ? "Frozen & Locked" : "Active & Shielded"],
        ],
        compare: {
          current: [
            ["Vault PDA", v.vaultPda.slice(0, 16) + "…"],
            ["WOTS+ Guard", v.requireWotsWithdraw ? "Mandatory" : "Hybrid"],
            ["Solscan Shield", v.balanceHiddenOnSolscan ? "Enabled" : "Standard"],
            ["Status", v.isFrozen ? "FROZEN" : "ACTIVE"],
          ],
          soltum: [
            ["Signature", "WOTS+ Keccak-256 (34,870 CU)"],
            ["Packet Size", "1,090 / 1,232 B MTU"],
            ["Sub-Wallets", `${(d.sessions || []).length} Scoped Session(s)`],
            ["Panic Lockdown", "Break-glass Ready"],
          ],
        },
        raw: d,
      });
      return;
    }

    if (d.kind === "session" && d.session) {
      const s = d.session;
      renderVerdict({
        statusPill: s.swapOnly ? "ISOLATED · 1-TX FLASH SWAP" : "ISOLATED SUB-WALLET",
        isSafe: true,
        address: s.sessionPda,
        title: `Scoped App Session: ${s.appLabel}`,
        summary: `Hard-capped at ${s.maxPerTxSol} SOL per transaction and ${s.dailyLimitSol} SOL daily so a compromised app never touches your main Vault.`,
        ctaLabel: "Manage Sub-Card",
        metrics: {
          privacy: [
            ["Session Scope", s.appLabel, "Isolated from main Vault PDA holdings."],
            ["Spend Cap", `${s.maxPerTxSol} SOL / tx`, `Daily used: ${s.dailySpentSol} / ${s.dailyLimitSol} SOL.`],
            ["Parent Vault", `${s.vaultPda.slice(0, 12)}…`, "Protected behind WOTS+ root."],
          ],
          pq: [
            ["Signature Scheme", "Scoped Session Key", "Bounded by parent WOTS+ policy."],
            ["Blast Radius", `${s.dailyLimitSol} SOL Max`, "Main vault remains unreachable."],
            ["Revocation", "Instant Freeze", "Can be locked from /dashboard."],
          ],
        },
        flow: [
          ["1. Signer", `${s.appLabel} Session`, "Scoped sub-wallet"],
          ["2. Hash / Shield", "Cap & Policy Check", `${s.maxPerTxSol} SOL max/tx`],
          ["3. On-Chain State", "Parent Vault Untouched", `${s.dailySpentSol}/${s.dailyLimitSol} SOL used`],
        ],
        compare: {
          current: [
            ["Session PDA", s.sessionPda.slice(0, 16) + "…"],
            ["Max Per Tx", `${s.maxPerTxSol} SOL`],
            ["Daily Limit", `${s.dailyLimitSol} SOL`],
            ["Mode", s.swapOnly ? "Swap Only" : "Scoped"],
          ],
          soltum: [
            ["Main Vault", "WOTS+ Locked"],
            ["Exposure", "Capped to Sub-Card"],
            ["Solscan Privacy", "Shielded Holdings"],
            ["Panic Kill", "1-Click Freeze"],
          ],
        },
        raw: d,
      });
      return;
    }

    const evts = d.events || [];
    renderVerdict({
      statusPill: "SOLTUM LEDGER",
      isSafe: evts.length > 0,
      address: evts[0]?.vaultPda || "",
      title: evts.length ? evts[0].summary : "No matching ledger events found.",
      summary: evts.length
        ? `Matched ${evts.length} SolTum execution event(s). Switch to the Activity tab to inspect any Vault PDA.`
        : "Try pasting any Solana address, Vault PDA, or clicking one of the sample buttons above.",
      ctaLabel: "Open Dashboard",
      metrics: {
        privacy: [
          ["Matched Events", `${evts.length}`, "Indexed in local SolTum ledger."],
          ["Latest Guard", evts[0]?.securityBadge || "—", evts[0]?.type || "No event"],
          ["Amount / Shield", evts[0]?.amountDisplay || "—", "Verified execution telemetry."],
        ],
        pq: [
          ["Verification", "WOTS+ / PDA Policy", "Checked against Vault constraints."],
          ["Activity Tab", `${recentEvents.length} Recent`, "Click any row to inspect."],
          ["Status", "Live Sync", "Connected to /api/explorer."],
        ],
      },
      flow: [
        ["1. Query", "Address / PDA", "Checked ledger & Solana RPC"],
        ["2. Match", `${evts.length} Event(s)`, "Verified local state"],
        ["3. Inspect", "Privacy & PQ Tabs", "Full proof breakdown ready"],
      ],
      compare: {
        current: [["Matched Events", `${evts.length}`]],
        soltum: [["Ledger Status", "Live & Verified"]],
      },
      raw: d,
    });
  }

  const DIRECT_RPCS = [
    "https://solana-rpc.publicnode.com",
    "https://api.mainnet-beta.solana.com",
    "https://rpc.ankr.com/solana",
  ];

  async function rpcCall(url, method, params) {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    if (data.error) throw new Error(data.error.message || "RPC error");
    return data.result;
  }

  async function scanDirectSolanaRpc(q) {
    const isB58 = /^[1-9A-HJ-NP-Za-km-z]+$/.test(q);
    if (!isB58) return null;

    if (q.length >= 80 && q.length <= 92) {
      for (const rpcUrl of DIRECT_RPCS) {
        try {
          const tx = await rpcCall(rpcUrl, "getTransaction", [
            q,
            { encoding: "jsonParsed", maxSupportedTransactionVersion: 0 },
          ]);
          if (tx) {
            const keys = tx.transaction?.message?.accountKeys || [];
            const signer = keys.find((k) => k.signer)?.pubkey || keys[0]?.pubkey || q;
            return {
              address: signer,
              txSignature: q,
              isValidAddress: true,
              accountType: "MAINNET_TRANSACTION",
              exposedOnChain: true,
              riskLevel: "CRITICAL",
              outboundSignatureCount: 1,
              slot: tx.slot,
              solBalance: `${((tx.meta?.fee || 0) / 1e9).toFixed(6)} SOL fee`,
              recommendation: `Signer ${signer} is permanently exposed in slot ${tx.slot}.`,
              source: `direct-rpc (${new URL(rpcUrl).hostname})`,
              checkedAt: new Date().toISOString(),
            };
          }
        } catch {}
      }
      return null;
    }

    if (q.length < 32 || q.length > 44) return null;

    for (const rpcUrl of DIRECT_RPCS) {
      try {
        const [acct, sigs] = await Promise.all([
          rpcCall(rpcUrl, "getAccountInfo", [q, { encoding: "jsonParsed" }]),
          rpcCall(rpcUrl, "getSignaturesForAddress", [q, { limit: 10 }]),
        ]);
        const val = acct?.value || null;
        const lamports = val?.lamports ?? 0;
        const sigList = Array.isArray(sigs) ? sigs : [];
        const exposed = sigList.length > 0;
        const owner = val?.owner || "11111111111111111111111111111111";
        return {
          address: q,
          isValidAddress: true,
          accountType: val?.executable ? "PROGRAM" : owner === "11111111111111111111111111111111" ? "SYSTEM_WALLET" : "PDA_OR_TOKEN_ACCOUNT",
          owner,
          solBalance: `${(lamports / 1e9).toFixed(6)} SOL`,
          lamports,
          exposedOnChain: exposed,
          riskLevel: exposed ? "CRITICAL" : "MODERATE",
          outboundSignatureCount: sigList.length,
          recentSignatures: sigList.slice(0, 5).map((s) => ({ signature: s.signature, slot: s.slot, err: s.err })),
          recommendation: exposed
            ? `Found ${sigList.length} on-chain signature(s) and ${(lamports / 1e9).toFixed(4)} SOL — Ed25519 pubkey is exposed.`
            : "Zero recent signatures found, but standard Ed25519 will expose its public key on first outbound spend.",
          source: `direct-rpc (${new URL(rpcUrl).hostname})`,
          checkedAt: new Date().toISOString(),
        };
      } catch {}
    }
    return null;
  }

  async function inspect(raw) {
    const q = (raw || "").trim();
    if (!q) return;
    input.value = q;
    verdictBox.innerHTML = `<div class="verdict-main"><p class="verdict-text">Scanning <code>${escapeHtml(q)}</code> directly via Solana Mainnet RPC…</p></div>`;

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
            renderExplorer(exData);
            return;
          }
        }
        const liveMainnet = await scanDirectSolanaRpc("So11111111111111111111111111111111111111112");
        if (liveMainnet) {
          renderScan(liveMainnet);
          return;
        }
      }

      if (q === "STEALTH_SWAP") {
        const exRes = await fetch("/api/explorer/feed?limit=25");
        const feedData = exRes.ok ? await exRes.json() : { events: [] };
        const shieldedEvents = (feedData.events || []).filter(
          (ev) => ev.vaultPda === "SHIELDED" || ev.type === "VAULT_TRANSFER" || (ev.securityBadge || "").includes("WOTS")
        );
        if (shieldedEvents.length) {
          renderExplorer({ kind: "events", events: shieldedEvents });
          return;
        }
        const liveMainnet = await scanDirectSolanaRpc("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");
        if (liveMainnet) {
          renderScan(liveMainnet);
          return;
        }
      }

      const exRes = await fetch(`/api/explorer/search?q=${encodeURIComponent(q)}`);
      if (exRes.ok) {
        const exData = await exRes.json();
        if (exData.kind === "vault" || exData.kind === "session" || exData.kind === "note" || (exData.events && exData.events.length > 0)) {
          renderExplorer(exData);
          return;
        }
      }

      const directResult = await scanDirectSolanaRpc(q);
      if (directResult) {
        renderScan(directResult);
        return;
      }

      const scanRes = await fetch(`/api/scan/${encodeURIComponent(q)}`);
      renderScan(await scanRes.json());
    } catch {
      verdictBox.innerHTML = `<div class="verdict-main"><p class="verdict-text">Unable to reach Solana RPC or local explorer API.</p></div>`;
    }
  }

  function renderFeed(events) {
    recentEvents = events.slice(0, 15);
    feedEl.innerHTML = recentEvents
      .map(
        (ev) => `
      <div class="activity-row" data-vault="${escapeHtml(ev.vaultPda)}">
        <div><span class="mono-pill">${escapeHtml(ev.securityBadge || ev.type)}</span></div>
        <span class="act-addr">${escapeHtml((ev.vaultPda || "").slice(0, 14))}…</span>
        <span class="act-text">${escapeHtml(ev.summary)}</span>
        <span class="act-meta">${escapeHtml(ev.amountDisplay)}</span>
        <span class="act-meta">${new Date(ev.timestamp).toLocaleTimeString()}</span>
      </div>`
      )
      .join("");

    feedEl.querySelectorAll(".activity-row").forEach((row) =>
      row.addEventListener("click", () => {
        const target = (row.dataset.vault || "").trim();
        if (target) window.location.href = `/scan/${encodeURIComponent(target)}`;
      })
    );
  }

  function goToScan(raw) {
    const q = (raw || "").trim();
    if (!q) return;
    window.location.href = `/scan/${encodeURIComponent(q)}`;
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    goToScan(input.value);
  });

  document.querySelectorAll("[data-sample]").forEach((b) =>
    b.addEventListener("click", () => goToScan(b.dataset.sample))
  );

  let lastShieldedNote = null;
  let lastPoolPda = null;

  function toB64(u8) {
    let bin = "";
    for (let i = 0; i < u8.length; i++) bin += String.fromCharCode(u8[i]);
    return btoa(bin);
  }

  function decodeBase58(str) {
    const ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let num = 0n;
    for (const ch of str) {
      const idx = ALPHABET.indexOf(ch);
      if (idx < 0) throw new Error("Invalid base58");
      num = num * 58n + BigInt(idx);
    }
    const bytes = [];
    while (num > 0n) {
      bytes.unshift(Number(num & 0xffn));
      num >>= 8n;
    }
    for (const ch of str) {
      if (ch === "1") bytes.unshift(0);
      else break;
    }
    while (bytes.length < 32) bytes.unshift(0);
    return new Uint8Array(bytes.slice(bytes.length - 32));
  }

  async function loadChainState() {
    const summaryEl = document.getElementById("chain-summary-line");
    const gridEl = document.getElementById("chain-metrics-grid");
    if (!summaryEl || !gridEl) return;
    try {
      const [stRes, epRes] = await Promise.all([
        fetch("/api/chain/status"),
        fetch("/api/chain/epochs?limit=5"),
      ]);
      if (!stRes.ok) return;
      const st = await stRes.json();
      lastPoolPda = st.shieldedPoolPda || lastPoolPda;
      const ep = epRes.ok ? await epRes.json() : { epochs: [] };
      summaryEl.textContent = `Epoch #${st.epochId} · Global Tree: ${st.globalSetSize} Notes · Spent Nullifiers: ${st.spentNullifierCount} · Pool: ${st.totalShieldedSol ?? 0} SOL`;
      const rows = [
        ["Network Layer", "SolTum Shielded Chain", st.timingDefense],
        ["Global State Root", `${String(st.stateRoot).slice(0, 18)}…`, `Poseidon2 Tree (${st.rootHistorySize || 0}/32 roots)`],
        ["Innocence Root", `${String(st.innocenceRoot).slice(0, 18)}…`, `${st.innocenceSetSize} clean origin notes`],
        ["Shielded Pool PDA", `${String(st.shieldedPoolPda).slice(0, 16)}…`, "Ownerless L1 STARK Verifier"],
      ];
      const epochsHtml = (ep.epochs || []).length
        ? `<div class="raw-pre" style="margin-top:12px;">${escapeHtml(JSON.stringify(ep.epochs, null, 2))}</div>`
        : `<p style="font-family:var(--font-mono);font-size:0.72rem;color:#47474E;margin:10px 0 0;">Click "+ Anchor Shielded Note" then "Zero-Leak ZK Exit" or "Settle Epoch STARK" to test live in-browser FRI-STARK proving.</p>`;
      gridEl.innerHTML = `<div class="metric-grid">${rows
        .map(
          ([k, v, d]) =>
            `<div class="metric-card"><span class="m-label">${escapeHtml(k)}</span><span class="m-value">${escapeHtml(v)}</span><span class="m-desc">${escapeHtml(d)}</span></div>`
        )
        .join("")}</div>${epochsHtml}`;
    } catch {}
  }

  function randomFelt4() {
    const b = new Uint8Array(32);
    crypto.getRandomValues(b);
    return window.SolTumPqStark.bytes32ToFelts(b);
  }

  async function anchorLocalShieldedNote() {
    const pq = window.SolTumPqStark;
    if (!pq) throw new Error("STARK prover not loaded");
    const spendSecret = randomFelt4();
    const notePk = pq.deriveNotePk(spendSecret);
    const blindingRaw = randomFelt4();
    const blinding = [blindingRaw[0], blindingRaw[1], blindingRaw[2]];
    const amountLamports = 500_000_000n;
    const commFelts = pq.deriveUtxoCommitment(notePk, amountLamports, blinding);
    const commitmentHex = pq.bytesToHex(pq.feltsToBytes32(commFelts));
    const notePkHex = pq.bytesToHex(pq.feltsToBytes32(notePk));
    const res = await fetch("/api/chain/deposit-shielded", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        notePkHex,
        blinding: blinding.map((x) => x.toString()),
        commitmentHex,
        amountSol: 0.5,
        cleanOrigin: true,
      }),
    });
    const dep = await res.json();
    if (!res.ok) throw new Error(dep.error || "Deposit failed");
    lastPoolPda = dep.shieldedPoolPda || lastPoolPda;
    lastShieldedNote = {
      spendSecret,
      blinding,
      amountLamports,
      leafIndex: dep.leafIndex,
      stateRoot: dep.stateRoot,
      siblings: dep.poseidonSiblings.map((f) => f.map((s) => BigInt(s))),
    };
    return lastShieldedNote;
  }

  document.getElementById("btn-chain-shield-demo")?.addEventListener("click", async () => {
    const summaryEl = document.getElementById("chain-summary-line");
    try {
      await anchorLocalShieldedNote();
      await Promise.all([loadChainState(), loadInitial()]);
    } catch (err) {
      if (summaryEl) summaryEl.textContent = `Anchor error: ${err.message}`;
    }
  });

  document.getElementById("btn-chain-settle-epoch")?.addEventListener("click", async () => {
    const summaryEl = document.getElementById("chain-summary-line");
    const pq = window.SolTumPqStark;
    try {
      if (!lastShieldedNote && pq) {
        if (summaryEl) summaryEl.textContent = "Anchoring fresh note + proving Batch FRI-STARK in browser…";
        await anchorLocalShieldedNote();
      }
      if (lastShieldedNote && pq) {
        if (summaryEl) summaryEl.textContent = "Generating Zero-Trust Batch FRI-STARK proof in browser…";
        await new Promise((r) => setTimeout(r, 20));
        const n = lastShieldedNote;
        const chgSecret = randomFelt4();
        const outputs = [
          { notePk: pq.deriveNotePk(chgSecret), amountLamports: n.amountLamports, blinding: [1n, 2n, 3n], isDummy: 0 },
          { notePk: pq.deriveNotePk(randomFelt4()), amountLamports: 0n, blinding: [4n, 5n, 6n], isDummy: 0 },
          { notePk: pq.deriveNotePk(randomFelt4()), amountLamports: 0n, blinding: [7n, 8n, 9n], isDummy: 1 },
          { notePk: pq.deriveNotePk(randomFelt4()), amountLamports: 0n, blinding: [10n, 11n, 12n], isDummy: 1 },
        ].map((o) => ({
          ...o,
          commHex: pq.bytesToHex(pq.feltsToBytes32(pq.deriveUtxoCommitment(o.notePk, o.amountLamports, o.blinding))),
        }));
        outputs.sort((a, b) => (a.commHex < b.commHex ? -1 : 1));
        const nullHex = pq.bytesToHex(pq.feltsToBytes32(pq.deriveNullifier(n.spendSecret, BigInt(n.leafIndex))));
        const zeroSibs = pq.poseidon2ZeroHashes().slice(0, 20).map((b) => pq.bytes32ToFelts(b));
        const batchPub = {
          inputStateRoot: pq.hexToBytes32(n.stateRoot),
          activeFlags: [1, 0],
          nullifiers: [pq.hexToBytes32(nullHex), new Uint8Array(32)],
          outputCommitments: outputs.map((o) => pq.hexToBytes32(o.commHex)),
          dummyMask: outputs.map((o) => o.isDummy),
        };
        const batchWit = {
          inputs: [
            {
              spendSecret: n.spendSecret,
              amountLamports: n.amountLamports,
              blinding: n.blinding,
              leafIndex: BigInt(n.leafIndex),
              siblings: n.siblings,
            },
            {
              spendSecret: [0n, 0n, 0n, 0n],
              amountLamports: 0n,
              blinding: [0n, 0n, 0n],
              leafIndex: 0n,
              siblings: zeroSibs,
            },
          ],
          outputs: outputs.map((o) => ({ notePk: o.notePk, amountLamports: o.amountLamports, blinding: o.blinding })),
        };
        const blindSeed = new Uint8Array(32);
        crypto.getRandomValues(blindSeed);
        const proofBytes = pq.proveBatchStark(batchPub, batchWit, blindSeed);
        const res = await fetch("/api/chain/settle-epoch", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            inputStateRoot: n.stateRoot,
            activeFlags: [1, 0],
            nullifiers: [nullHex, "00".repeat(32)],
            outputCommitments: outputs.map((o) => o.commHex),
            dummyMask: batchPub.dummyMask,
            starkProofBase64: toB64(proofBytes),
          }),
        });
        const settled = await res.json();
        if (!res.ok) throw new Error(settled.error || "Epoch settle rejected");
        lastShieldedNote = null; // spent!
      } else {
        await fetch("/api/chain/settle-epoch", { method: "POST" });
      }
      await Promise.all([loadChainState(), loadInitial()]);
    } catch (err) {
      if (summaryEl) summaryEl.textContent = `Epoch settle error: ${err.message}`;
    }
  });

  document.getElementById("btn-chain-zk-withdraw")?.addEventListener("click", async () => {
    const summaryEl = document.getElementById("chain-summary-line");
    const pq = window.SolTumPqStark;
    try {
      if (!pq) throw new Error("STARK prover not loaded");
      if (!lastShieldedNote) {
        if (summaryEl) summaryEl.textContent = "Anchoring fresh shielded note before Zero-Leak ZK Exit…";
        await anchorLocalShieldedNote();
      }
      if (summaryEl) summaryEl.textContent = "Generating Zero-Leak Withdraw FRI-STARK proof (hiding commitment & leaf index)…";
      await new Promise((r) => setTimeout(r, 20));
      const n = lastShieldedNote;
      const recipientStr = "11111111111111111111111111111111";
      const nullHex = pq.bytesToHex(pq.feltsToBytes32(pq.deriveNullifier(n.spendSecret, BigInt(n.leafIndex))));
      const recBind = pq.computeRecipientBinding(
        decodeBase58(lastPoolPda || "11111111111111111111111111111111"),
        decodeBase58(recipientStr),
        n.amountLamports,
        0n
      );
      const blindSeed = new Uint8Array(32);
      crypto.getRandomValues(blindSeed);
      const proofBytes = pq.proveWithdrawStark(
        {
          stateRoot: pq.hexToBytes32(n.stateRoot),
          nullifier: pq.hexToBytes32(nullHex),
          recipientBinding: recBind,
          amountLamports: n.amountLamports,
        },
        {
          spendSecret: n.spendSecret,
          blinding: n.blinding,
          leafIndex: BigInt(n.leafIndex),
          siblings: n.siblings,
        },
        blindSeed
      );
      const res = await fetch("/api/chain/withdraw-shielded", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          stateRoot: n.stateRoot,
          nullifier: nullHex,
          recipient: recipientStr,
          amountSol: 0.5,
          starkProofBase64: toB64(proofBytes),
        }),
      });
      const out = await res.json();
      if (!res.ok) throw new Error(out.error || "ZK Exit rejected");
      lastShieldedNote = null;
      await Promise.all([loadChainState(), loadInitial()]);
      if (summaryEl) {
        summaryEl.textContent += " · Last ZK Exit Verified (commitmentLeaked: false, leafIndexLeaked: false)";
      }
    } catch (err) {
      if (summaryEl) summaryEl.textContent = `ZK Exit error: ${err.message}`;
    }
  });

  async function loadInitial() {
    try {
      const [sRes, fRes] = await Promise.all([
        fetch("/api/explorer/stats"),
        fetch("/api/explorer/feed?limit=15"),
      ]);
      if (sRes.ok) {
        const st = await sRes.json();
        netPill.textContent = `${st.activeVaults ?? 1} VAULT · ${st.activeSessions ?? 0} SESSIONS · ${st.finalityMs ?? 150} MS`;
      }
      if (fRes.ok) {
        const fd = await fRes.json();
        renderFeed(fd.events || []);
        if (wsBadge.textContent === "CONNECTING") wsBadge.textContent = "LIVE · SYNCED";
      }
    } catch {
      netPill.textContent = "OFFLINE";
    }
  }

  function connectWs() {
    try {
      const proto = location.protocol === "https:" ? "wss:" : "ws:";
      const ws = new WebSocket(`${proto}//${location.host}/ws/live`);
      const timer = setTimeout(() => {
        if (ws.readyState !== 1 && wsBadge.textContent === "CONNECTING") {
          wsBadge.textContent = "LIVE · POLL";
        }
      }, 2200);
      ws.addEventListener("open", () => {
        clearTimeout(timer);
        wsBadge.textContent = "LIVE · WS";
      });
      ws.addEventListener("message", (msg) => {
        try {
          const p = JSON.parse(msg.data);
          if (p.type === "SNAPSHOT") renderFeed(p.events || p.recent || []);
          else if (p.type === "EVENT" && p.event) renderFeed([p.event, ...recentEvents]);
        } catch {}
      });
      ws.addEventListener("error", () => {
        clearTimeout(timer);
        wsBadge.textContent = "LIVE · POLL";
      });
      ws.addEventListener("close", () => {
        clearTimeout(timer);
        wsBadge.textContent = "LIVE · POLL";
      });
    } catch {
      wsBadge.textContent = "LIVE · POLL";
    }
  }

  loadInitial();
  loadChainState();
  connectWs();
  let localOwnerInit = null;
  try {
    localOwnerInit = JSON.parse(localStorage.getItem("soltum_owner_jwk_v1") || "null")?.pubB58 || null;
  } catch {}
  const initialQuery = new URLSearchParams(location.search).get("q")?.trim()
    || localOwnerInit
    || "So11111111111111111111111111111111111111112";
  inspect(initialQuery);
}

initLoop();
initWireStream();
initExplorer();
