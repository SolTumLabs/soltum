/**
 * SolTum Dashboard (/dashboard)
 * - Option D Layout: Curved Blue Hero + Transfer & Block + PANIC BLOCK Bar + Create & Share Bot Key + Fuel Tank + Recent Activity + Sub-Wallet Cards
 * - Uses browser WebCrypto Ed25519 signing for real authenticated API calls to /api/vault/*, /api/sessions/*, /api/notes/*, /api/fuel-tank/*, /api/privacy/*
 */

const esc = (s) =>
  String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");

/* ---------------- 0. BASE58 & WEBCRYPTO ED25519 SIGNER ---------------- */
const B58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

function toBase58(bytes) {
  const arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  if (!arr.length) return "";
  const digits = [0];
  for (let i = 0; i < arr.length; i++) {
    let carry = arr[i];
    for (let j = 0; j < digits.length; j++) {
      carry += digits[j] << 8;
      digits[j] = carry % 58;
      carry = (carry / 58) | 0;
    }
    while (carry > 0) {
      digits.push(carry % 58);
      carry = (carry / 58) | 0;
    }
  }
  let out = "";
  for (let k = 0; k < arr.length && arr[k] === 0; k++) out += "1";
  for (let q = digits.length - 1; q >= 0; q--) out += B58_ALPHABET[digits[q]];
  return out;
}

function base64UrlToBytes(b64u) {
  const b64 = b64u.replace(/-/g, "+").replace(/_/g, "/") + "===".slice((b64u.length + 3) % 4);
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

async function getOwnerSigner() {
  const STORAGE_KEY = "soltum_owner_jwk_v1";
  let stored = null;
  try {
    stored = JSON.parse(localStorage.getItem(STORAGE_KEY) || "null");
  } catch {}

  let privateKey;
  let pubB58;

  let privJwkCached = stored?.priv || null;
  if (stored?.priv && stored?.pubB58) {
    privateKey = await crypto.subtle.importKey("jwk", stored.priv, "Ed25519", true, ["sign"]);
    pubB58 = stored.pubB58;
  } else {
    const kp = await crypto.subtle.generateKey("Ed25519", true, ["sign", "verify"]);
    privJwkCached = await crypto.subtle.exportKey("jwk", kp.privateKey);
    const pubJwk = await crypto.subtle.exportKey("jwk", kp.publicKey);
    pubB58 = toBase58(base64UrlToBytes(pubJwk.x));
    privateKey = kp.privateKey;
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ priv: privJwkCached, pubB58 }));
  }

  return {
    owner: pubB58,
    getFlexSecretB58() {
      return privJwkCached?.d ? toBase58(base64UrlToBytes(privJwkCached.d)) : "UNAVAILABLE";
    },
    async signAuth(action) {
      const timestampMs = Date.now();
      const msg = new TextEncoder().encode(`SOLTUM_AUTH_V1:${action}:${pubB58}:${timestampMs}`);
      const sigBuf = await crypto.subtle.sign("Ed25519", privateKey, msg);
      return {
        timestampMs,
        signatureBase58: toBase58(new Uint8Array(sigBuf)),
      };
    },
  };
}

async function generateRandomPubkeyB58() {
  const kp = await crypto.subtle.generateKey("Ed25519", true, ["sign", "verify"]);
  const pubJwk = await crypto.subtle.exportKey("jwk", kp.publicKey);
  return toBase58(base64UrlToBytes(pubJwk.x));
}

/* ---------------- 1. MINI 3D ISOMETRIC QUANTUM BLOCK ---------------- */
function initMiniCube() {
  const canvas = document.getElementById("mini-cube-canvas");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const COS30 = 0.8660254;
  let open = true;
  let amt = 0.8;

  const cubes = [];
  for (let k = 0; k < 4; k++) {
    for (let i = 0; i < 3; i++) {
      for (let j = 0; j < 3; j++) cubes.push({ i, j, k });
    }
  }
  cubes.sort((a, b) => a.i + a.j + a.k - (b.i + b.j + b.k));

  canvas.parentElement.addEventListener("click", () => {
    open = !open;
  });

  const iso = (gx, gy, gz, cx, cy, u) => [
    cx + (gx - gy) * COS30 * u,
    cy + (gx + gy) * 0.5 * u - gz * u,
  ];

  function poly(pts, fill) {
    ctx.beginPath();
    pts.forEach((p, idx) => (idx === 0 ? ctx.moveTo(p[0], p[1]) : ctx.lineTo(p[0], p[1])));
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.stroke();
  }

  function frame(now) {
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

      const target = open ? 0.85 + 0.08 * Math.sin(now / 850) : 0.1;
      amt += (target - amt) * 0.12;
      const u = Math.min(w, h) / 7.8;
      const cx = w * 0.5;
      const cy = h * 0.65 + u * 0.9;
      const spread = 1 + 0.25 * amt;
      const zGap = 1 + 0.72 * amt;

      ctx.strokeStyle = "#0B0B0D";
      ctx.lineWidth = 0.7;
      ctx.lineJoin = "round";

      for (const c of cubes) {
        const rx = (c.i - 1) * spread - 0.5;
        const ry = (c.j - 1) * spread - 0.5;
        const lz = c.k * zGap;
        const isBlue = c.k === 2;

        const top = [iso(rx, ry, lz + 1, cx, cy, u), iso(rx + 1, ry, lz + 1, cx, cy, u), iso(rx + 1, ry + 1, lz + 1, cx, cy, u), iso(rx, ry + 1, lz + 1, cx, cy, u)];
        const left = [iso(rx, ry + 1, lz + 1, cx, cy, u), iso(rx + 1, ry + 1, lz + 1, cx, cy, u), iso(rx + 1, ry + 1, lz, cx, cy, u), iso(rx, ry + 1, lz, cx, cy, u)];
        const right = [iso(rx + 1, ry, lz + 1, cx, cy, u), iso(rx + 1, ry + 1, lz + 1, cx, cy, u), iso(rx + 1, ry + 1, lz, cx, cy, u), iso(rx + 1, ry, lz, cx, cy, u)];

        poly(left, isBlue ? "#2337FF" : "#EFEFEA");
        poly(right, isBlue ? "#1322C4" : "#DFDFD9");
        poly(top, isBlue ? "#5767FF" : "#FFFFFF");
      }
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

/* ---------------- 2. DASHBOARD STATE & LIVE API ---------------- */
async function initDashboard() {
  const signer = await getOwnerSigner();

  let currentVault = null;
  let sessions = [];
  let cardIndex = 0;
  let allEvents = [];
  let activeFilter = "ALL";
  let txMode = "VAULT";
  let selectedBot = "MAESTRO";
  let botSwapOnly = true;
  let lastSharedKeyString = "";

  const wsBadge = document.getElementById("ws-status");
  const vaultLabel = document.getElementById("vault-label");
  const privacyPill = document.getElementById("privacy-balance-pill");
  const vaultCapsEl = document.getElementById("vault-caps-display");
  const vaultKeyShortEl = document.getElementById("vault-key-short");
  const rootKeyMaskedEl = document.getElementById("root-key-masked");
  const copyVaultBtn = document.getElementById("copy-vault-btn");
  const copyRootBtn = document.getElementById("copy-root-btn");

  const pillHideBalance = document.getElementById("pill-hide-balance");
  const pillWotsLock = document.getElementById("pill-wots-lock");
  const pillDrainerGuard = document.getElementById("pill-drainer-guard");
  const pillBlindedRpc = document.getElementById("pill-blinded-rpc");
  const pillAutoSweep = document.getElementById("pill-auto-sweep");
  const pillPanicLock = document.getElementById("pill-panic-lock");
  let autoSweepOn = true;
  const freezeBtn = document.getElementById("btn-freeze-vault");
  const killAllBtn = document.getElementById("btn-kill-all");
  const panicBar = document.getElementById("btn-panic-block");
  const transferStatus = document.getElementById("transfer-status");
  const txRecipientInput = document.getElementById("tx-recipient");
  const txAmountInput = document.getElementById("tx-amount");

  const botDailyCapInput = document.getElementById("bot-daily-cap");
  const sharedBotPreview = document.getElementById("shared-bot-key-preview");
  const copyBotKeyBtn = document.getElementById("btn-copy-bot-key");

  const statDailySpent = document.getElementById("stat-daily-spent");
  const statGlobalCaps = document.getElementById("stat-global-caps");
  const footTank = document.getElementById("foot-tank-status");
  const feedEl = document.getElementById("dash-feed");
  let drainersBlocked = true;
  let blindedRpcOn = true;

  // Sub-wallet 2-card deck refs
  const deckStage = document.getElementById("subwallet-deck-stage");
  const dotsEl = document.getElementById("card-dots");
  const riskShieldPop = document.getElementById("risk-shield-pop");
  const riskShieldClose = document.getElementById("risk-shield-close");

  function openRiskShield() {
    riskShieldPop?.classList.add("is-open");
  }
  function closeRiskShield() {
    riskShieldPop?.classList.remove("is-open");
  }
  riskShieldClose?.addEventListener("click", closeRiskShield);
  document.addEventListener("click", (e) => {
    if (
      riskShieldPop?.classList.contains("is-open") &&
      !riskShieldPop.contains(e.target) &&
      !e.target.closest("[data-card-copy], [data-card-help]")
    ) {
      closeRiskShield();
    }
  });

  // Drawer refs
  const drawer = document.getElementById("cmd-drawer");
  const backdrop = document.getElementById("drawer-backdrop");
  const drawerTitle = document.getElementById("drawer-title");
  const drawerBody = document.getElementById("drawer-content");
  const drawerLog = document.getElementById("drawer-log");

  const logOut = (obj) => {
    drawerLog.textContent = typeof obj === "string" ? obj : JSON.stringify(obj, null, 2);
  };

  function toggleDrawer(open) {
    drawer.classList.toggle("is-open", open);
    backdrop.classList.toggle("is-open", open);
  }
  document.getElementById("drawer-close").addEventListener("click", () => toggleDrawer(false));
  backdrop.addEventListener("click", () => toggleDrawer(false));

  function setToggleVisual(btn, isOn, textWhenOn, textWhenOff) {
    if (!btn) return;
    btn.classList.toggle("is-on", isOn);
    btn.setAttribute("aria-pressed", String(isOn));
    btn.querySelector("span:first-child").textContent = isOn ? textWhenOn : textWhenOff;
  }

  function getSolscanViewLabel(v) {
    const bal = Number(v.vaultBalanceSol ?? 0).toFixed(2);
    if (!v.balanceHiddenOnSolscan) return `${bal} SOL · PUBLIC`;
    return v.privacyTransport === "OMNIBUS_STEALTH_SWEEP"
      ? "0.00 SOL · SWEPT"
      : "ENCRYPTED · PARSE ERR";
  }

  function renderVault() {
    if (!currentVault) return;
    const v = currentVault;
    const bal = Number(v.vaultBalanceSol ?? 0).toFixed(2);
    const solscanLabel = getSolscanViewLabel(v);
    const transport = v.privacyTransport || "TOKEN_2022_CONFIDENTIAL";

    vaultLabel.textContent = `QUANTUM VAULT · ${v.isFrozen ? "FROZEN (PANIC BLOCK)" : "ACTIVE"} · ${v.requireWotsWithdraw ? "WOTS+ MANDATORY" : "HYBRID"}`;
    privacyPill.textContent = `SOLSCAN: ${solscanLabel}`;
    vaultCapsEl.innerHTML = `${bal} SOL <span style="font-size:0.9rem;color:#D9E0FF;font-family:var(--font-mono)">· ${v.globalMaxPerTxSol}/tx · ${v.dailyLimitSol}/day</span>`;
    vaultKeyShortEl.textContent = `Vault: ${v.vaultPda.slice(0, 6)}…${v.vaultPda.slice(-5)}`;
    rootKeyMaskedEl.textContent = "Root: ••••••••";

    const flexL1Pill = document.getElementById("flex-l1-pill");
    const flexSolscanView = document.getElementById("flex-solscan-view");
    const flexKey1Preview = document.getElementById("flex-key1-preview");
    if (flexL1Pill) {
      flexL1Pill.textContent = v.isFrozen ? "L1 FROZEN · SAFE TO LEAK" : "2-OF-2 ARMED";
      flexL1Pill.className = v.isFrozen ? "mono-pill" : "mono-pill is-white";
    }
    if (flexSolscanView) flexSolscanView.textContent = `Solscan: ${solscanLabel}`;
    if (flexKey1Preview) flexKey1Preview.textContent = `Key 1: ${signer.owner.slice(0, 6)}…${signer.owner.slice(-5)}`;
    document.querySelectorAll("[data-privacy-transport]").forEach((btn) => {
      btn.className =
        btn.dataset.privacyTransport === transport ? "btn btn-obsidian btn-sm" : "btn btn-white btn-sm";
    });

    const setSlider = (btn, on) => {
      if (!btn) return;
      btn.classList.toggle("is-on", !!on);
      btn.setAttribute("aria-pressed", String(!!on));
    };
    setSlider(pillHideBalance, !!v.balanceHiddenOnSolscan);
    setSlider(pillWotsLock, !!v.requireWotsWithdraw);
    setSlider(pillDrainerGuard, drainersBlocked);

    const glassWrap = document.getElementById("glass-panic-wrap");
    if (glassWrap) glassWrap.classList.toggle("is-broken", !!v.isFrozen);
    setSlider(pillBlindedRpc, blindedRpcOn);
    setSlider(pillAutoSweep, autoSweepOn);
    setSlider(pillPanicLock, !!v.isFrozen);

    freezeBtn.textContent = v.isFrozen ? "Unfreeze Vault" : "Freeze Vault";
    if (panicBar) {
      panicBar.classList.toggle("is-locked", !!v.isFrozen);
      panicBar.title = v.isFrozen
        ? "VAULT LOCKED — Click to Unfreeze Vault"
        : "PANIC BLOCK — Instant Vault Freeze + Kill All Bot Sessions";
    }
    if (statDailySpent) statDailySpent.textContent = `${Number(v.dailySpentSol || 0).toFixed(2)} SOL`;
    if (statGlobalCaps) statGlobalCaps.textContent = `${v.globalMaxPerTxSol}/tx · ${v.dailyLimitSol}/day`;
  }

  async function copyText(spanEl, origText, value) {
    if (!value) return;
    try {
      await navigator.clipboard.writeText(value);
      spanEl.textContent = "Copied!";
      setTimeout(() => (spanEl.textContent = origText), 1300);
    } catch {}
  }

  copyVaultBtn?.addEventListener("click", (e) => {
    e.preventDefault();
  });

  copyRootBtn?.addEventListener("click", () => {
    if (!currentVault) return;
    copyText(rootKeyMaskedEl, "Root: ••••••••", currentVault.wotsMerkleRootHex);
  });

  function buildSlotHtml(s, slotIdx, absIdx) {
    if (!s) {
      return `
        <div class="flip-slot">
          <div class="flip-card">
            <div class="card-face card-front is-empty" data-open-slot-new="1">
              <span class="card-label">+ Add Sub-Wallet</span>
              <span class="card-sub">Maestro · GMGN · Axiom</span>
            </div>
          </div>
        </div>`;
    }
    const statusText = !s.isActive ? "REVOKED" : s.isPaused ? "PAUSED" : "ACTIVE";
    return `
      <div class="flip-slot" data-slot="${slotIdx}" data-abs-idx="${absIdx}">
        <div class="flip-card">
          <div class="card-face card-front">
            <div class="card-top">
              <span class="card-label">${esc(s.appLabel)}</span>
              <button type="button" class="btn btn-white btn-sm" data-card-flip="front">↻ Flip</button>
            </div>
            <div>
              <div class="card-amount">${esc(s.dailyLimitSol)} SOL</div>
              <div class="card-sub">Risk Limit · Auto-Sweep Above</div>
            </div>
            <div class="card-foot" style="justify-content:flex-end;gap:7px">
              <button type="button" class="card-copy-btn" data-card-copy title="Click to copy sub-wallet key">
                <span>${esc((s.sessionPubkey || s.sessionPda).slice(0, 6))}…${esc((s.sessionPubkey || s.sessionPda).slice(-4))}</span>
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                  <rect x="9" y="9" width="13" height="13" rx="2"/>
                  <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
                </svg>
              </button>
              <button type="button" class="card-help-btn" data-card-help title="Sub-Wallet Risk Shield">
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                  <circle cx="12" cy="12" r="9"/>
                  <path d="M9.5 9.5a2.5 2.5 0 0 1 4.9.7c0 1.6-2.4 2.1-2.4 3.5"/>
                  <circle cx="12" cy="17.2" r="0.6" fill="currentColor"/>
                </svg>
              </button>
            </div>
          </div>

          <div class="card-face card-back">
            <div class="card-top">
              <span class="card-label">EDIT · ${esc(s.appLabel)}</span>
              <button type="button" class="btn btn-obsidian btn-sm" data-card-flip="back">↻ Front</button>
            </div>
            <input class="input" data-edit-daily type="number" step="0.1" min="0.05" value="${esc(s.dailyLimitSol)}" title="Risk Limit (SOL)" placeholder="Risk Limit (SOL)" />
            <div class="card-foot">
              <button type="button" class="btn btn-obsidian btn-sm" data-card-save>Save</button>
              <button type="button" class="btn btn-white btn-sm" data-card-pause>${s.isPaused ? "Resume" : "Pause"}</button>
              <button type="button" class="btn btn-white btn-sm" data-card-revoke>Revoke</button>
            </div>
          </div>
        </div>
      </div>`;
  }

  function renderSubWalletCard() {
    if (!sessions.length) {
      deckStage.innerHTML = buildSlotHtml(null, 0, -1) + buildSlotHtml(null, 1, -1);
      dotsEl.innerHTML = "";
      deckStage.querySelectorAll("[data-open-slot-new]").forEach((el) =>
        el.addEventListener("click", () => openPanel("session"))
      );
      return;
    }

    cardIndex = ((cardIndex % sessions.length) + sessions.length) % sessions.length;
    const firstIdx = cardIndex;
    const secondIdx = sessions.length > 1 ? (cardIndex + 1) % sessions.length : -1;

    deckStage.innerHTML =
      buildSlotHtml(sessions[firstIdx], 0, firstIdx) +
      buildSlotHtml(secondIdx >= 0 ? sessions[secondIdx] : null, 1, secondIdx);

    deckStage.querySelectorAll("[data-open-slot-new]").forEach((el) =>
      el.addEventListener("click", () => openPanel("session"))
    );

    deckStage.querySelectorAll(".flip-slot[data-abs-idx]").forEach((slotEl) => {
      const idx = Number(slotEl.dataset.absIdx);
      if (idx < 0) return;
      const flipEl = slotEl.querySelector(".flip-card");

      slotEl.querySelector('[data-card-flip="front"]')?.addEventListener("click", () =>
        flipEl.classList.add("is-flipped")
      );
      slotEl.querySelector("[data-card-copy]")?.addEventListener("click", async (e) => {
        const s = sessions[idx];
        if (!s) return;
        const keyToCopy = s.sessionPubkey || s.sessionPda;
        const btn = e.currentTarget;
        const keySpan = btn.querySelector("span");
        const orig = keySpan.textContent;
        openRiskShield();
        try {
          await navigator.clipboard.writeText(keyToCopy);
          keySpan.textContent = "✓";
          setTimeout(() => (keySpan.textContent = orig), 1100);
        } catch {}
      });
      slotEl.querySelector("[data-card-help]")?.addEventListener("click", () => {
        if (riskShieldPop?.classList.contains("is-open")) {
          closeRiskShield();
        } else {
          openRiskShield();
        }
      });
      slotEl.querySelector('[data-card-flip="back"]')?.addEventListener("click", () =>
        flipEl.classList.remove("is-flipped")
      );

      slotEl.querySelector("[data-card-save]")?.addEventListener("click", async () => {
        const s = sessions[idx];
        if (!s) return;
        const nextDaily = Number(slotEl.querySelector("[data-edit-daily]").value);
        const auth = await signer.signAuth(`SESSION_UPDATE:${s.sessionPda}`);
        const res = await fetch(`/api/sessions/${encodeURIComponent(s.sessionPda)}`, {
          method: "PATCH",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ owner: signer.owner, auth, maxPerTxSol: nextDaily, dailyLimitSol: nextDaily }),
        });
        const data = await res.json();
        logOut(data);
        if (data.session) sessions[idx] = data.session;
        renderSubWalletCard();
      });

      slotEl.querySelector("[data-card-pause]")?.addEventListener("click", async () => {
        const s = sessions[idx];
        if (!s) return;
        const auth = await signer.signAuth(`SESSION_UPDATE:${s.sessionPda}`);
        const res = await fetch(`/api/sessions/${encodeURIComponent(s.sessionPda)}`, {
          method: "PATCH",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ owner: signer.owner, auth, isPaused: !s.isPaused }),
        });
        const data = await res.json();
        if (data.session) sessions[idx] = data.session;
        renderSubWalletCard();
      });

      slotEl.querySelector("[data-card-revoke]")?.addEventListener("click", async () => {
        const s = sessions[idx];
        if (!s) return;
        const auth = await signer.signAuth(`SESSION_REVOKE:${s.sessionPda}`);
        const res = await fetch(`/api/sessions/${encodeURIComponent(s.sessionPda)}/revoke`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ owner: signer.owner, auth }),
        });
        const data = await res.json();
        if (data.session) sessions[idx] = data.session;
        renderSubWalletCard();
      });
    });

    dotsEl.innerHTML = sessions
      .map((_, i) => `<span class="dot${i === cardIndex ? " is-active" : ""}" data-idx="${i}"></span>`)
      .join("");
    dotsEl.querySelectorAll(".dot").forEach((d) =>
      d.addEventListener("click", () => {
        cardIndex = Number(d.dataset.idx);
        renderSubWalletCard();
      })
    );
  }

  function renderFeed() {
    const filtered = allEvents.filter((e) => {
      if (activeFilter === "ALL") return true;
      if (activeFilter === "SWAP") return (e.type || "").includes("SWAP") || (e.securityBadge || "").includes("SWAP");
      return (e.type || "").includes("BLOCK") || (e.type || "").includes("FROZEN") || (e.securityBadge || "").includes("BLOCK") || (e.securityBadge || "").includes("PANIC");
    });

    feedEl.innerHTML = filtered
      .slice(0, 20)
      .map(
        (ev) => `
      <div class="act-row">
        <div><span class="mono-pill">${esc(ev.securityBadge || ev.type)}</span></div>
        <span class="act-pda">${esc((ev.vaultPda || "").slice(0, 14))}…</span>
        <span class="act-sum">${esc(ev.summary)}</span>
        <span class="act-val">${esc(ev.amountDisplay)}</span>
        <span class="act-val">${new Date(ev.timestamp).toLocaleTimeString()}</span>
      </div>`
      )
      .join("");
  }

  document.querySelectorAll("[data-filter]").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeFilter = btn.dataset.filter;
      document.querySelectorAll("[data-filter]").forEach((b) => {
        b.className = b === btn ? "btn btn-obsidian btn-sm" : "btn btn-white btn-sm";
      });
      renderFeed();
    });
  });

  // 6 ON/OFF Feature Pills with 0ms Optimistic Toggle (Zero User Wait)
  pillHideBalance?.addEventListener("click", async () => {
    if (!currentVault) return;
    const prevHidden = !!currentVault.balanceHiddenOnSolscan;
    const nextHidden = !prevHidden;
    // 0ms instant UI update — settle on backend asynchronously
    currentVault.balanceHiddenOnSolscan = nextHidden;
    renderVault();

    const auth = await signer.signAuth("VAULT_SETTINGS");
    const res = await fetch("/api/vault/settings", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        balanceHiddenOnSolscan: nextHidden,
      }),
    });
    const data = await res.json();
    logOut(data);
    if (res.ok && data.vault) {
      currentVault = data.vault;
      renderVault();
    } else {
      currentVault.balanceHiddenOnSolscan = prevHidden;
      renderVault();
    }
  });

  // Solscan Hiding Transport Switcher (Token-2022 Confidential Error vs Omnibus 0 SOL Sweep)
  document.querySelectorAll("[data-privacy-transport]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      if (!currentVault) return;
      const mode = btn.dataset.privacyTransport;
      currentVault.privacyTransport = mode;
      currentVault.balanceHiddenOnSolscan = true;
      renderVault();

      const auth = await signer.signAuth("VAULT_SETTINGS");
      const res = await fetch("/api/vault/settings", {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          balanceHiddenOnSolscan: true,
          privacyTransport: mode,
        }),
      });
      if (res.ok) {
        const data = await res.json();
        logOut(data);
        if (data.vault) {
          currentVault = data.vault;
          renderVault();
        }
      }
    });
  });

  // 2-of-2 Key-Leak Flex: Copy Member 1 private key & simulate direct validator drain/swap/burn
  document.getElementById("btn-share-key1")?.addEventListener("click", async () => {
    if (!currentVault) return;
    const shareBtn = document.getElementById("btn-share-key1");
    const flexStatus = document.getElementById("flex-validator-status");
    const payload = `SOLTUM_2OF2_FLEX vault=${currentVault.vaultPda} balance=${(currentVault.vaultBalanceSol ?? 0).toFixed(2)}SOL key1Pub=${signer.owner} key1Secret=${signer.getFlexSecretB58()} frozen=${currentVault.isFrozen}`;
    await copyText(shareBtn, "Share Key 1", payload);
    if (flexStatus) {
      flexStatus.textContent = currentVault.isFrozen
        ? "Key 1 copied · Frozen on L1: direct validator drains FAIL."
        : "Key 1 copied · Turn Freeze ON to test direct validator rejection.";
    }
  });

  document.querySelectorAll("[data-sim-attack]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      if (!currentVault) return;
      const action = btn.dataset.simAttack || "TRANSFER";
      const flexStatus = document.getElementById("flex-validator-status");
      if (flexStatus) flexStatus.textContent = `Testing direct validator ${action} with valid Key 1…`;

      const auth = await signer.signAuth("VALIDATOR_ATTACK_TEST");
      const res = await fetch("/api/vault/simulate-validator-attack", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          action,
          amountSol: Number(currentVault.vaultBalanceSol || 0) > 0 ? currentVault.vaultBalanceSol : 1,
        }),
      });
      const data = await res.json();
      logOut(data);
      if (flexStatus) {
        flexStatus.textContent =
          data.consensusStatus === "REJECTED_BY_VALIDATOR"
            ? `KEY 1 VALID ✓ · Direct ${action} REJECTED (0 SOL drained · L1 Frozen)`
            : `KEY 1 VALID ✓ · Freeze OFF (Turn Freeze ON to block L1 co-sign)`;
      }
    });
  });

  pillWotsLock?.addEventListener("click", async () => {
    if (!currentVault) return;
    const auth = await signer.signAuth("VAULT_SETTINGS");
    const res = await fetch("/api/vault/settings", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        requireWotsWithdraw: !currentVault.requireWotsWithdraw,
      }),
    });
    const data = await res.json();
    logOut(data);
    if (data.vault) {
      currentVault = data.vault;
      renderVault();
    }
  });

  pillDrainerGuard?.addEventListener("click", async () => {
    drainersBlocked = !drainersBlocked;
    pillDrainerGuard.classList.toggle("is-on", drainersBlocked);
    pillDrainerGuard.setAttribute("aria-pressed", String(drainersBlocked));
    const res = await fetch("/api/privacy/mint-safety/So11111111111111111111111111111111111111112");
    if (res.ok) logOut(await res.json());
  });

  pillBlindedRpc?.addEventListener("click", async () => {
    blindedRpcOn = !blindedRpcOn;
    pillBlindedRpc.classList.toggle("is-on", blindedRpcOn);
    pillBlindedRpc.setAttribute("aria-pressed", String(blindedRpcOn));
    if (blindedRpcOn && currentVault) {
      const res = await fetch("/api/privacy/blinded-accounts", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ addresses: [currentVault.vaultPda], decoyCount: 6, offlineMock: false }),
      });
      if (res.ok) logOut(await res.json());
    }
  });

  pillAutoSweep?.addEventListener("click", async () => {
    autoSweepOn = !autoSweepOn;
    pillAutoSweep.classList.toggle("is-on", autoSweepOn);
    pillAutoSweep.setAttribute("aria-pressed", String(autoSweepOn));
    if (autoSweepOn) {
      const auth = await signer.signAuth("FUELTANK_REGISTER");
      const res = await fetch("/api/fuel-tank/register", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          appLabel: `${selectedBot} FUEL`,
          botKind: selectedBot === "AXIOM" ? "CUSTOM" : selectedBot,
          floatCapSol: 1.0,
          dailyRefillCapSol: 3.0,
        }),
      });
      if (res.ok) logOut(await res.json());
    }
  });

  pillPanicLock?.addEventListener("click", async () => {
    if (!currentVault) return;
    if (currentVault.isFrozen) {
      await toggleVaultFreeze(false);
      return;
    }
    await toggleVaultFreeze(true);
    const killAuth = await signer.signAuth("SESSION_KILL_ALL");
    await fetch("/api/sessions/kill-all", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth: killAuth }),
    });
    await loadVaultState(currentVault.vaultPda);
  });

  // Transfer & Block Box
  document.querySelectorAll("[data-tx-mode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      txMode = btn.dataset.txMode;
      document.querySelectorAll("[data-tx-mode]").forEach((b) => {
        b.className = b === btn ? "btn btn-obsidian btn-sm" : "btn btn-white btn-sm";
      });
      transferStatus.textContent =
        txMode === "CASH_NOTE"
          ? "0-Gas Cash Note mode · Mints unlinked offline voucher."
          : "Vault Send mode · Protected by WOTS+ & daily caps.";
    });
  });

  document.getElementById("btn-send-transfer")?.addEventListener("click", async () => {
    const recipient = txRecipientInput.value.trim() || "11111111111111111111111111111111";
    const amountSol = Number(txAmountInput.value);
    if (!amountSol || amountSol <= 0) {
      transferStatus.textContent = "Enter a valid SOL amount > 0.";
      return;
    }

    if (txMode === "CASH_NOTE") {
      const auth = await signer.signAuth("NOTE_CREATE");
      const res = await fetch("/api/notes/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ owner: signer.owner, auth, amountSol }),
      });
      const data = await res.json();
      logOut(data);
      transferStatus.textContent = res.ok
        ? `0-Gas Note minted (${amountSol} SOL) · PDA ${data.note.notePda.slice(0, 8)}…`
        : data.error || "Cash Note failed";
      return;
    }

    const auth = await signer.signAuth("VAULT_TRANSFER");
    const res = await fetch("/api/vault/transfer", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth, recipient, amountSol, mode: "VAULT" }),
    });
    const data = await res.json();
    logOut(data);
    if (res.ok && data.vault) {
      currentVault = data.vault;
      renderVault();
      transferStatus.textContent = data.summary;
    } else {
      transferStatus.textContent = data.error || "Transfer blocked by Vault Guard.";
    }
  });

  async function toggleVaultFreeze(targetFreeze) {
    const auth = await signer.signAuth(targetFreeze ? "VAULT_FREEZE" : "VAULT_UNFREEZE");
    const res = await fetch("/api/vault/freeze", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth, freeze: targetFreeze }),
    });
    const data = await res.json();
    logOut(data);
    if (data.vault) {
      currentVault = data.vault;
      renderVault();
    } else if (currentVault) {
      currentVault.isFrozen = !!targetFreeze;
      renderVault();
    }
    return res.ok;
  }

  freezeBtn?.addEventListener("click", async () => {
    if (!currentVault) return;
    const next = !currentVault.isFrozen;
    await toggleVaultFreeze(next);
    if (transferStatus) {
      transferStatus.textContent = next
        ? "Vault FROZEN · All outgoing transfers & bots blocked."
        : "Vault UNFROZEN · Normal guard caps restored.";
    }
  });

  killAllBtn?.addEventListener("click", async () => {
    if (!currentVault) return;
    const auth = await signer.signAuth("SESSION_KILL_ALL");
    const res = await fetch("/api/sessions/kill-all", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth }),
    });
    const data = await res.json();
    logOut(data);
    if (transferStatus) {
      transferStatus.textContent = res.ok
        ? `Killed all bot sessions (Epoch ${data.newEpoch}).`
        : data.error || "Kill-all failed";
    }
    await loadVaultState(currentVault.vaultPda);
  });

  // BREAK-GLASS PANIC BUTTON: Shatter glass shards + Freeze Vault & Kill All (or Reset)
  function spawnGlassShards(wrap, clientX, clientY) {
    const rect = wrap.getBoundingClientRect();
    const ox = clientX ? clientX - rect.left : rect.width * 0.5;
    const oy = clientY ? clientY - rect.top : rect.height * 0.5;
    const shapes = [
      "polygon(0 0, 100% 15%, 45% 100%)",
      "polygon(15% 0, 100% 55%, 0 100%)",
      "polygon(0 25%, 90% 0, 65% 100%)",
      "polygon(20% 0, 100% 35%, 30% 100%)",
    ];
    for (let i = 0; i < 12; i++) {
      const shard = document.createElement("span");
      shard.className = "glass-shard";
      const angle = (Math.PI * 2 * i) / 12 + (Math.random() - 0.5) * 0.4;
      const dist = 36 + Math.random() * 68;
      shard.style.left = `${ox - 7}px`;
      shard.style.top = `${oy - 7}px`;
      shard.style.clipPath = shapes[i % shapes.length];
      shard.style.setProperty("--sx", `${Math.cos(angle) * dist}px`);
      shard.style.setProperty("--sy", `${Math.sin(angle) * dist + 14}px`);
      shard.style.setProperty("--sr", `${Math.round((Math.random() - 0.5) * 260)}deg`);
      wrap.appendChild(shard);
      setTimeout(() => shard.remove(), 660);
    }
  }

  document.getElementById("glass-panic-btn")?.addEventListener("click", async (e) => {
    if (!currentVault) return;
    const wrap = document.getElementById("glass-panic-wrap");
    if (currentVault.isFrozen) {
      await toggleVaultFreeze(false);
      if (transferStatus) transferStatus.textContent = "Glass restored · Vault unfrozen.";
      return;
    }
    if (wrap) {
      wrap.classList.add("is-broken");
      spawnGlassShards(wrap, e.clientX, e.clientY);
    }
    await toggleVaultFreeze(true);
    const killAuth = await signer.signAuth("SESSION_KILL_ALL");
    await fetch("/api/sessions/kill-all", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth: killAuth }),
    });
    if (transferStatus) transferStatus.textContent = "GLASS BROKEN · Vault frozen & all bot keys revoked.";
    await loadVaultState(currentVault.vaultPda);
  });

  // SLIM VERTICAL PANIC BLOCK BAR: Atomic Freeze + Kill All (or Unfreeze when locked)
  panicBar?.addEventListener("click", async () => {
    if (!currentVault) return;
    if (currentVault.isFrozen) {
      await toggleVaultFreeze(false);
      transferStatus.textContent = "PANIC BLOCK cleared · Vault unfrozen.";
      return;
    }
    await toggleVaultFreeze(true);
    const killAuth = await signer.signAuth("SESSION_KILL_ALL");
    await fetch("/api/sessions/kill-all", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ owner: signer.owner, auth: killAuth }),
    });
    transferStatus.textContent = "PANIC BLOCK ACTIVE · Vault frozen & all bot keys revoked.";
    await loadVaultState(currentVault.vaultPda);
  });

  // Create & Share Bot Key Box (Maestro / GMGN / Axiom / Phantom)
  document.querySelectorAll("[data-bot]").forEach((btn) => {
    btn.addEventListener("click", () => {
      selectedBot = btn.dataset.bot;
      document.querySelectorAll("[data-bot]").forEach((b) => {
        b.className = b === btn ? "btn btn-obsidian btn-sm" : "btn btn-white btn-sm";
      });
    });
  });

  document.getElementById("btn-create-bot-key")?.addEventListener("click", async () => {
    const dailyLimitSol = Number(botDailyCapInput.value) || 1.0;
    const sessionPubkey = await generateRandomPubkeyB58();
    const auth = await signer.signAuth("SESSION_CREATE");

    const res = await fetch("/api/sessions/create", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        sessionPubkey,
        appLabel: `${selectedBot} BOT`,
        swapOnly: false,
        maxPerTxSol: dailyLimitSol,
        hourlyLimitSol: dailyLimitSol,
        dailyLimitSol,
        ttlHours: 24,
      }),
    });
    const data = await res.json();
    logOut(data);
    if (data.session) {
      sessions.push(data.session);
      cardIndex = Math.max(0, sessions.length - 2);
      renderSubWalletCard();
      lastSharedKeyString = `soltum://${selectedBot.toLowerCase()}?session=${data.session.sessionPda}&key=${sessionPubkey}&cap=${dailyLimitSol}`;
      sharedBotPreview.textContent = `${selectedBot}: ${sessionPubkey.slice(0, 10)}…${sessionPubkey.slice(-6)} (${dailyLimitSol} SOL/d)`;
    }
  });

  copyBotKeyBtn?.addEventListener("click", () => {
    if (!lastSharedKeyString) return;
    copyText(copyBotKeyBtn, "Copy for Bot", lastSharedKeyString);
  });

  // Vault Limits & Privacy Box Handlers
  document.getElementById("btn-save-vault-limits")?.addEventListener("click", async () => {
    if (!currentVault) return;
    const globalMaxPerTxSol = Number(vaultEditTx?.value) || 2;
    const dailyLimitSol = Number(vaultEditDay?.value) || 10;
    const auth = await signer.signAuth("VAULT_LIMITS");
    const res = await fetch("/api/vault/limits", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        globalMaxPerTxSol,
        hourlyLimitSol: Math.max(globalMaxPerTxSol, Number((dailyLimitSol / 2).toFixed(2))),
        dailyLimitSol,
      }),
    });
    const data = await res.json();
    logOut(data);
    if (data.vault) {
      currentVault = data.vault;
      renderVault();
      if (transferStatus) transferStatus.textContent = `Vault limits updated (${globalMaxPerTxSol}/tx · ${dailyLimitSol}/day).`;
    }
  });

  document.getElementById("btn-pq-seal")?.addEventListener("click", async () => {
    const res = await fetch("/api/privacy/pq-pubkey");
    if (res.ok) {
      const data = await res.json();
      logOut(data);
      transferStatus.textContent = `ML-KEM-768 key active (${(data.publicKeyBase64 || "").slice(0, 14)}…).`;
    }
  });

  // Fuel Tank Refill & Sweep
  document.getElementById("btn-refill-tank")?.addEventListener("click", async () => {
    const auth = await signer.signAuth("FUELTANK_REGISTER");
    const res = await fetch("/api/fuel-tank/register", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        appLabel: `${selectedBot} FUEL`,
        botKind: selectedBot === "AXIOM" ? "CUSTOM" : selectedBot,
        floatCapSol: 1.0,
        dailyRefillCapSol: 3.0,
      }),
    });
    const data = await res.json();
    logOut(data);
    const p = data.profile || data.subWallet;
    if (p) {
      const cap = Number(p.floatCapSol ?? (p.floatCapLamports ? Number(p.floatCapLamports) / 1e9 : 1.0));
      footTank.textContent = `${cap} SOL CAP`;
      transferStatus.textContent = `Fuel Tank armed (${cap} SOL auto-sweep cap).`;
    }
  });

  // Quick Fuel Tank Sweep
  document.getElementById("btn-quick-sweep")?.addEventListener("click", async () => {
    const s = sessions[cardIndex];
    if (!s) {
      transferStatus.textContent = "Create a bot sub-wallet first to sweep excess SOL.";
      return;
    }
    const auth = await signer.signAuth("FUELTANK_SWEEP");
    const res = await fetch("/api/fuel-tank/sweep", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth,
        sessionPda: s.sessionPda,
        currentBalanceSol: 2.0,
        mode: "EXCESS_ABOVE_CAP",
      }),
    });
    const data = await res.json();
    logOut(data);
    transferStatus.textContent = res.ok
      ? `Auto-swept excess SOL from ${s.appLabel} back to Vault.`
      : data.error || "Register Fuel Tank first in Configure Tank.";
  });

  // Sub-Wallet 2-Card Swipe
  document.getElementById("btn-prev-card").addEventListener("click", () => {
    cardIndex--;
    renderSubWalletCard();
  });
  document.getElementById("btn-next-card").addEventListener("click", () => {
    cardIndex++;
    renderSubWalletCard();
  });

  // Slide-Over Drawer Panels
  function openPanel(mode) {
    const vPda = currentVault?.vaultPda || "";
    const blocks = {
      create: `
        <div class="drawer-section">
          <div class="pane-h">Create Quantum Vault (Depth-9 · 512 Keys)</div>
          <label class="field">Owner Pubkey (Browser Ed25519)<input class="input" id="f-c-owner" value="${esc(signer.owner)}" readonly /></label>
          <label class="field">Max / Tx SOL<input class="input" id="f-c-tx" type="number" value="2" /></label>
          <label class="field">Daily Cap SOL<input class="input" id="f-c-day" type="number" value="10" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-create-vault">Generate WOTS+ Root &amp; Create</button>
        </div>`,
      load: `
        <div class="drawer-section">
          <div class="pane-h">Load Already-Created Vault</div>
          <label class="field">Vault PDA or Owner<input class="input" id="f-load-q" value="${esc(vPda)}" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-load-vault">Load Vault State</button>
        </div>`,
      session: `
        <div class="drawer-section">
          <div class="pane-h">Add Bot Sub-Wallet</div>
          <label class="field">Bot / Platform Label<input class="input" id="f-s-label" value="GMGN SNIPER" /></label>
          <label class="field">Risk Limit (SOL)<input class="input" id="f-s-day" type="number" value="1.5" step="0.1" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-create-session">Create Sub-Wallet</button>
        </div>`,
      tank: `
        <div class="drawer-section">
          <div class="pane-h">Bot Fuel Tank (99 SOL Safe · 1 SOL Active)</div>
          <label class="field">Bot Label<input class="input" id="f-t-label" value="MAESTRO FUEL" /></label>
          <label class="field">Float Cap (SOL)<input class="input" id="f-t-float" type="number" value="1.0" step="0.1" /></label>
          <label class="field">Daily Refill Cap (SOL)<input class="input" id="f-t-daily" type="number" value="3.0" step="0.5" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-reg-tank">Register Fuel Tank</button>
        </div>`,
      notes: `
        <div class="drawer-section">
          <div class="pane-h">Gasless Private Cash Notes (0 SOL Gas)</div>
          <label class="field">Amount (SOL)<input class="input" id="f-n-amt" type="number" value="1.0" step="0.1" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-mint-note">Mint Offline Cash Note</button>
        </div>`,
      firewall: `
        <div class="drawer-section">
          <div class="pane-h">Localhost:8899 Anti-Drain Firewall</div>
          <label class="field">Check Token Mint Safety<input class="input" id="f-fw-mint" value="So11111111111111111111111111111111111111112" /></label>
          <button type="button" class="btn btn-obsidian btn-sm" id="act-check-mint">Check Rug / Transfer Tax</button>
        </div>`,
      recovery: `
        <div class="drawer-section">
          <div class="pane-h">Recovery &amp; Post-Quantum Tools</div>
          <div style="display:flex;gap:8px;flex-wrap:wrap">
            <button type="button" class="btn btn-obsidian btn-sm" id="act-heartbeat">180-Day Heartbeat</button>
            <button type="button" class="btn btn-white btn-sm" id="act-pq-key">Fetch ML-KEM-768 Key</button>
          </div>
        </div>`,
    };

    drawerTitle.textContent = mode === "all" ? "ALL SOLTUM CONTROLS" : `SOLTUM · ${mode.toUpperCase()}`;
    drawerBody.innerHTML = mode === "all" ? Object.values(blocks).join("") : blocks[mode] || blocks.load;
    toggleDrawer(true);

    document.getElementById("act-create-vault")?.addEventListener("click", async () => {
      const auth = await signer.signAuth("VAULT_CREATE");
      const res = await fetch("/api/vault/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          globalMaxPerTxSol: Number(document.getElementById("f-c-tx").value),
          dailyLimitSol: Number(document.getElementById("f-c-day").value),
          balanceHiddenOnSolscan: true,
        }),
      });
      const data = await res.json();
      logOut(data);
      if (data.vault) {
        currentVault = data.vault;
        localStorage.setItem("soltum_owner_vault_pda", data.vault.vaultPda);
        renderVault();
      }
    });

    document.getElementById("act-load-vault")?.addEventListener("click", async () => {
      const q = document.getElementById("f-load-q").value.trim();
      if (q) await loadVaultState(q);
    });

    document.getElementById("act-create-session")?.addEventListener("click", async () => {
      const auth = await signer.signAuth("SESSION_CREATE");
      const riskLimit = Number(document.getElementById("f-s-day").value) || 1.0;
      const res = await fetch("/api/sessions/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          appLabel: document.getElementById("f-s-label").value.trim(),
          maxPerTxSol: riskLimit,
          hourlyLimitSol: riskLimit,
          dailyLimitSol: riskLimit,
          swapOnly: false,
        }),
      });
      const data = await res.json();
      logOut(data);
      if (data.session) {
        sessions.push(data.session);
        cardIndex = sessions.length - 1;
        renderSubWalletCard();
      }
    });

    document.getElementById("act-reg-tank")?.addEventListener("click", async () => {
      const auth = await signer.signAuth("FUELTANK_REGISTER");
      const res = await fetch("/api/fuel-tank/register", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          appLabel: document.getElementById("f-t-label").value.trim(),
          botKind: "MAESTRO",
          floatCapSol: Number(document.getElementById("f-t-float").value),
          dailyRefillCapSol: Number(document.getElementById("f-t-daily").value),
        }),
      });
      const data = await res.json();
      logOut(data);
      const p = data.profile || data.subWallet;
      if (p) {
        const cap = Number(p.floatCapSol ?? (p.floatCapLamports ? Number(p.floatCapLamports) / 1e9 : 1.0));
        footTank.textContent = `${cap} SOL CAP`;
      }
    });

    document.getElementById("act-mint-note")?.addEventListener("click", async () => {
      const auth = await signer.signAuth("NOTE_CREATE");
      const res = await fetch("/api/notes/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth,
          amountSol: Number(document.getElementById("f-n-amt").value),
        }),
      });
      logOut(await res.json());
    });

    document.getElementById("act-check-mint")?.addEventListener("click", async () => {
      const m = document.getElementById("f-fw-mint").value.trim() || "So11111111111111111111111111111111111111112";
      const res = await fetch(`/api/privacy/mint-safety/${encodeURIComponent(m)}`);
      logOut(await res.json());
    });

    document.getElementById("act-heartbeat")?.addEventListener("click", async () => {
      const auth = await signer.signAuth("RECOVERY_HEARTBEAT");
      const res = await fetch("/api/recovery/heartbeat", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ owner: signer.owner, auth }),
      });
      logOut(await res.json());
    });

    document.getElementById("act-pq-key")?.addEventListener("click", async () => {
      const res = await fetch("/api/privacy/pq-pubkey");
      logOut(await res.json());
    });
  }

  document.querySelectorAll("[data-open-drawer]").forEach((btn) =>
    btn.addEventListener("click", () => openPanel(btn.dataset.openDrawer))
  );

  async function loadVaultState(vaultOrOwner) {
    const res = await fetch(`/api/vault/${encodeURIComponent(vaultOrOwner)}`);
    if (!res.ok) return false;
    const data = await res.json();
    currentVault = data.vault;
    sessions = data.sessions || [];
    renderVault();
    renderSubWalletCard();

    const tankRes = await fetch(`/api/fuel-tank/${encodeURIComponent(currentVault.vaultPda)}`);
    if (tankRes.ok) {
      const td = await tankRes.json();
      const firstTank = td.subWallets?.[0];
      if (firstTank) {
        const cap = Number(firstTank.floatCapSol ?? (firstTank.floatCapLamports ? Number(firstTank.floatCapLamports) / 1e9 : 1.0));
        if (footTank) footTank.textContent = `${cap} SOL CAP`;
      }
    }
    return true;
  }

  async function ensureOwnerVault() {
    // Try loading vault owned by this browser's Ed25519 keypair first
    const loaded = await loadVaultState(signer.owner);
    if (loaded) return;

    // Create a real authenticated Vault + default Maestro Bot Sub-Wallet for this browser
    const cAuth = await signer.signAuth("VAULT_CREATE");
    const vRes = await fetch("/api/vault/create", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        owner: signer.owner,
        auth: cAuth,
        globalMaxPerTxSol: 2,
        hourlyLimitSol: 3,
        dailyLimitSol: 10,
        balanceHiddenOnSolscan: true,
      }),
    });
    if (vRes.ok) {
      const vd = await vRes.json();
      currentVault = vd.vault;
      const sAuth1 = await signer.signAuth("SESSION_CREATE");
      const pub1 = await generateRandomPubkeyB58();
      const sRes1 = await fetch("/api/sessions/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth: sAuth1,
          sessionPubkey: pub1,
          appLabel: "MAESTRO BOT",
          swapOnly: true,
          maxPerTxSol: 0.25,
          hourlyLimitSol: 0.5,
          dailyLimitSol: 1.0,
        }),
      });
      const sAuth2 = await signer.signAuth("SESSION_CREATE");
      const pub2 = await generateRandomPubkeyB58();
      const sRes2 = await fetch("/api/sessions/create", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          owner: signer.owner,
          auth: sAuth2,
          sessionPubkey: pub2,
          appLabel: "GMGN BOT",
          swapOnly: true,
          maxPerTxSol: 0.5,
          hourlyLimitSol: 1.0,
          dailyLimitSol: 2.0,
        }),
      });
      sessions = [];
      if (sRes1.ok) {
        const sd1 = await sRes1.json();
        if (sd1.session) {
          sessions.push(sd1.session);
          lastSharedKeyString = `soltum://maestro?session=${sd1.session.sessionPda}&key=${pub1}&cap=1`;
          if (sharedBotPreview) {
            sharedBotPreview.textContent = `MAESTRO: ${pub1.slice(0, 10)}…${pub1.slice(-6)} (1 SOL/d)`;
          }
        }
      }
      if (sRes2.ok) {
        const sd2 = await sRes2.json();
        if (sd2.session) sessions.push(sd2.session);
      }
      renderVault();
      renderSubWalletCard();
    }
  }

  async function bootData() {
    try {
      const feedRes = await fetch("/api/explorer/feed?limit=25");
      if (feedRes.ok) {
        const fd = await feedRes.json();
        allEvents = fd.events || [];
        renderFeed();
      }
      await ensureOwnerVault();
    } catch {}

    try {
      const proto = location.protocol === "https:" ? "wss:" : "ws:";
      const ws = new WebSocket(`${proto}//${location.host}/ws/live`);
      ws.addEventListener("open", () => { if (wsBadge) wsBadge.textContent = "LIVE"; });
      ws.addEventListener("message", (m) => {
        try {
          const p = JSON.parse(m.data);
          if (p.type === "SNAPSHOT") {
            allEvents = p.events || p.recent || [];
            renderFeed();
          } else if (p.type === "EVENT" && p.event) {
            allEvents = [p.event, ...allEvents];
            renderFeed();
          }
        } catch {}
      });
      ws.addEventListener("close", () => { if (wsBadge) wsBadge.textContent = "POLL"; });
    } catch {
      if (wsBadge) wsBadge.textContent = "OFFLINE";
    }
  }

  bootData();
}

initMiniCube();
initDashboard();
