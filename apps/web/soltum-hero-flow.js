/**
 * SolTum Hero Flow (Exact Metrivo Channel-Flow Cubic-Bezier Canvas Engine)
 * - Uses Tessel dark-blue block palette (#1322C4 / #2337FF) + light blue (#93A2FF / #C5CFFF) + white (#FFFFFF).
 * - Strictly monochrome buttons & status pills (<RULE[user_global]>): #FFFFFF/#000000 and #141418/#26262E only.
 * - Reads copy/streams/chips from `window.__SOLTUM_HERO_FLOW__` (generated from soltum-copy-map.json).
 */
const DEFAULT_CONFIG = {
  eyebrow: "SOLTUM PROTOCOL · OPEN-SOURCE QUANTUM CHAIN",
  headline: "Post-Quantum, Ready.",
  subhead:
    "Normal wallets leak your key and balance the moment you send. SolTum hides your SOL on Solscan and locks funds behind private post quantum proofs.",
  subheadMobile:
    "SolTum is an open source quantum security and privacy layer on top of Solana.",
  primaryBtn: { label: "See 4-Layer Architecture", href: "#soltum-cube-hero" },
  secondaryBtn: { label: "Inspect Live Stack", href: "#stack" },
  proofText: "1,090 B post-quantum proof · 34,870 CU on Solana · Expanding to SolTum Chain",
  beforeLabel: "Before SolTum",
  afterLabel: "With SolTum",
  streams: [
    {
      channel: "quantum",
      label: "Quantum",
      messages: [
        "Ed25519 pubkey exposed on first outbound tx · harvest-now-decrypt-later",
        "Shor's attack targeting reused wallet signature on Solscan",
      ],
    },
    {
      channel: "drainer",
      label: "Drainers",
      messages: [
        "Hidden SetAuthority drain inside blind Phantom popup",
        "Token-2022 99% transfer tax rug hidden in swap route",
      ],
    },
    {
      channel: "bot",
      label: "Bot Leaks",
      messages: [
        "Telegram sniper API key breached · 100 SOL exposed",
        "Unlimited session approval draining main cold wallet",
      ],
    },
    {
      channel: "duress",
      label: "Coercion",
      messages: [
        "Physical wrench coercion attempt on main wallet",
        "Replay attack trying spent WOTS+ leaf #14",
      ],
    },
  ],
  output:
    "VAULT-01 · 99 SOL locked (0 Ed25519 leaked) ✓      BOT-TANK · 1 SOL capped 0.25/tx ✓      FIREWALL :8899 · Phishing aborted ✓      WOTS+ PROOF · 1,090 B · 34,870 CU ✓      ",
  chips: [
    "Blocked SetAuthority drain",
    "Verified WOTS+ in 34,870 CU",
    "Capped sniper bot to 1 SOL",
    "Frozen via Panic leaf #260",
    "99 SOL locked in Quantum Vault",
    "Zero Ed25519 key exposed",
  ],
};

const ICONS = {
  quantum: {
    rects: [[4, 4, 16, 16, 4]],
    paths: ["M9 9h6v6H9z", "M12 2v2M12 20v2M2 12h2M20 12h2"],
  },
  drainer: {
    rects: [[3, 5, 18, 14, 3]],
    paths: ["M4 7l8 6 8-6", "M9 14l6-4"],
  },
  bot: {
    rects: [[4, 6, 16, 12, 3]],
    paths: ["M9 12h.01M15 12h.01M12 2v4"],
  },
  duress: {
    rects: [[4, 3, 16, 18, 3]],
    paths: ["M8 9h8M8 13h8M8 17h5"],
  },
};

function buildCubicLut(p0, p1, p2, p3) {
  const pt = (t) => {
    const u = 1 - t;
    const uu = u * u;
    const tt = t * t;
    return [
      uu * u * p0[0] + 3 * uu * t * p1[0] + 3 * u * tt * p2[0] + tt * t * p3[0],
      uu * u * p0[1] + 3 * uu * t * p1[1] + 3 * u * tt * p2[1] + tt * t * p3[1],
    ];
  };
  const ang = (t) => {
    const u = 1 - t;
    const dx =
      3 * u * u * (p1[0] - p0[0]) +
      6 * u * t * (p2[0] - p1[0]) +
      3 * t * t * (p3[0] - p2[0]);
    const dy =
      3 * u * u * (p1[1] - p0[1]) +
      6 * u * t * (p2[1] - p1[1]) +
      3 * t * t * (p3[1] - p2[1]);
    return Math.atan2(dy, dx);
  };

  const pts = [];
  const cum = [0];
  for (let i = 0; i <= 800; i++) {
    const p = pt(i / 800);
    pts.push(p);
    if (i > 0) {
      cum.push(cum[i - 1] + Math.hypot(p[0] - pts[i - 1][0], p[1] - pts[i - 1][1]));
    }
  }
  const len = cum[800];
  const lut = new Float32Array(Math.ceil(len + 2) * 3);
  let k = 0;
  for (let s = 0; s <= len + 1; s++) {
    const target = Math.min(s, len);
    while (k < 799 && cum[k + 1] < target) k++;
    const span = cum[k + 1] - cum[k] || 1;
    const frac = Math.min(1, Math.max(0, (target - cum[k]) / span));
    const t = (k + frac) / 800;
    const p = pt(t);
    lut[s * 3] = p[0];
    lut[s * 3 + 1] = p[1];
    lut[s * 3 + 2] = ang(t);
  }
  return { len, lut };
}

function repeatGlyphs(glyphs, minLen) {
  const unit = glyphs.reduce((acc, g) => acc + g.width, 0) || 1;
  const out = [];
  let total = 0;
  while (total < minLen + unit) {
    out.push(...glyphs);
    total += unit;
  }
  return { glyphs: out, unit };
}

function initHeroFlow() {
  const root = document.getElementById("soltum-hero-flow");
  if (!root) return;
  if (window.location.pathname !== "/" && window.location.pathname !== "/index.html") {
    root.style.display = "none";
    const hdr = document.querySelector("#main header");
    if (hdr) hdr.style.removeProperty("position");
    return;
  }

  const cfg = { ...DEFAULT_CONFIG, ...(window.__SOLTUM_HERO_FLOW__ || {}) };

  const eyebrowEl = root.querySelector("[data-shf='eyebrow']");
  const h1El = root.querySelector("[data-shf='headline']");
  const subEl = root.querySelector("[data-shf='subhead']");
  const btn1El = root.querySelector("[data-shf='btn1']");
  const btn2El = root.querySelector("[data-shf='btn2']");
  const proofEl = root.querySelector("[data-shf='proof']");
  const stageEl = root.querySelector("[data-shf='stage']");
  const canvas = root.querySelector("[data-shf='canvas']");
  const beforeLabelEl = root.querySelector("[data-shf='before-label']");
  const afterLabelEl = root.querySelector("[data-shf='after-label']");
  const hubEl = root.querySelector("[data-shf='hub']");
  const chipSlotEl = root.querySelector("[data-shf='chip-slot']");

  if (eyebrowEl) eyebrowEl.textContent = cfg.eyebrow;
  if (h1El) h1El.textContent = cfg.headline;
  if (subEl) {
    const fullEl = subEl.querySelector(".shf-sub-full");
    const shortEl = subEl.querySelector(".shf-sub-short");
    if (fullEl && shortEl) {
      fullEl.textContent = cfg.subhead;
      shortEl.textContent = cfg.subheadMobile || cfg.subhead;
    } else {
      subEl.textContent = cfg.subhead;
    }
  }
  if (btn1El) {
    btn1El.textContent = cfg.primaryBtn.label;
    btn1El.setAttribute("href", cfg.primaryBtn.href);
  }
  if (btn2El) {
    btn2El.textContent = cfg.secondaryBtn.label;
    btn2El.setAttribute("href", cfg.secondaryBtn.href);
  }
  if (proofEl) proofEl.textContent = cfg.proofText;
  if (beforeLabelEl) beforeLabelEl.textContent = cfg.beforeLabel;
  if (afterLabelEl) afterLabelEl.textContent = cfg.afterLabel;

  const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
  const PAD = 64;
  const FONT_FAMILY = '"Inter", "Inter Tight", system-ui, -apple-system, sans-serif';
  const SPEED = 52;
  const LINE_COLOR = "#93A2FF";
  const TEXT_COLOR = "#FFFFFF";
  const ACCENT_LINE = "#D9E0FF";
  const LABEL_COLOR = "#C5CFFF";

  let model = null;
  let dims = { w: 0, h: 0 };
  let chipIdx = 0;

  // Rotating status pill (strictly solid white monochrome per <RULE[user_global]>)
  function renderChip(idx, animate) {
    if (!chipSlotEl || !cfg.chips?.length) return;
    const text = cfg.chips[idx % cfg.chips.length];
    const oldEl = chipSlotEl.querySelector(".shf-chip.is-current");
    if (oldEl && animate) {
      oldEl.classList.remove("is-current");
      oldEl.classList.add("is-out");
      setTimeout(() => oldEl.remove(), 300);
    } else if (oldEl) {
      oldEl.remove();
    }

    const narrow = dims.w > 0 && dims.w < 760;
    const chip = document.createElement("div");
    chip.className = `shf-chip is-current${animate ? " is-in" : ""}`;
    const checkSz = narrow ? 12 : 15;
    chip.innerHTML = `<svg width="${checkSz}" height="${checkSz}" viewBox="0 0 24 24" fill="none" stroke="#000000" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l5 5L20 7"/></svg><span>${text}</span>`;
    chipSlotEl.appendChild(chip);
  }

  renderChip(0, false);
  if (!reducedMotion && cfg.chips?.length > 1) {
    setInterval(() => {
      chipIdx++;
      renderChip(chipIdx, true);
    }, 2600);
  }

  function rebuildGeometry() {
    if (!stageEl) return;
    const w = stageEl.offsetWidth;
    const h = stageEl.offsetHeight;
    if (!w || !h) return;
    dims = { w, h };

    const narrow = w < 760;
    const ultraNarrow = w < 480;
    const fontSize = ultraNarrow ? 9.5 : narrow ? 11 : 15;
    const sidePad = ultraNarrow ? 6 : narrow ? 16 : 48;
    const cx = narrow ? Math.round(w * 0.43) : w / 2;
    const cy = narrow ? Math.round(h * 0.62) : h - 140;
    const hubSize = ultraNarrow ? 44 : narrow ? 52 : 76;
    const hubR = hubSize / 2;
    const laneGap = ultraNarrow ? 42 : narrow ? 56 : 88;
    const iconSize = ultraNarrow ? 12 : narrow ? 14 : 18;
    const activeStreams = narrow ? cfg.streams.slice(0, 3) : cfg.streams;

    if (hubEl) {
      hubEl.style.left = `${cx}px`;
      hubEl.style.top = `${cy}px`;
      hubEl.style.width = `${hubSize}px`;
      hubEl.style.height = `${hubSize}px`;
    }
    if (chipSlotEl) {
      chipSlotEl.style.left = `${narrow ? Math.round(w / 2) : cx}px`;
      chipSlotEl.style.top = `${narrow ? Math.max(30, cy - hubR - 54) : cy - hubR * 1.45 - 42}px`;
    }

    const measurer = document.createElement("canvas").getContext("2d");
    if (measurer) measurer.font = `500 ${fontSize}px ${FONT_FAMILY}`;
    const measure = (ch) => (measurer ? measurer.measureText(ch).width : fontSize * 0.55) || 4;

    const streamsIn = activeStreams.map((st, idx) => {
      const y0 = cy - (laneGap * (activeStreams.length - 1)) / 2 + idx * laneGap - (narrow ? 6 : 8);
      const sx = narrow ? 0 : sidePad;
      const ex = cx - hubR - (narrow ? 2 : 0);
      const pts = [
        [sx, y0],
        [sx + (ex - sx) * 0.48, y0],
        [sx + (ex - sx) * 0.66, cy],
        [ex, cy],
      ];
      const glyphs = [];
      for (const msg of st.messages) {
        glyphs.push({ icon: st.channel, width: iconSize + (narrow ? 7 : 10) });
        for (const ch of `${msg}        `) {
          glyphs.push({ char: ch, width: measure(ch) });
        }
      }
      const { len, lut } = buildCubicLut(...pts);
      return { y0, sx, pts, label: st.label, run: { ...repeatGlyphs(glyphs, len), len, lut } };
    });

    const ox = cx + hubR + (narrow ? 2 : 0);
    const outSpan = w + (narrow ? 8 : 40) - ox;
    const lift = narrow ? Math.min(26, outSpan * 0.08) : Math.min(52, outSpan * 0.085);
    const outPts = [
      [ox, cy],
      [ox + outSpan * 0.45, cy],
      [ox + outSpan * 0.6, cy - lift * 0.45],
      [w + (narrow ? 8 : 40), cy - lift],
    ];
    const outCurve = buildCubicLut(...outPts);
    const outClean = cfg.output.replace(/\s+/g, " ").trim() + "      ";
    const outGlyphs = [...outClean].map((ch) => ({ char: ch, width: measure(ch) }));
    const outRun = { ...repeatGlyphs(outGlyphs, outCurve.len), len: outCurve.len, lut: outCurve.lut };

    model = { w, h, narrow, fontSize, iconSize, streamsIn, outPts, outRun };

    const labelTop = narrow ? 4 : (streamsIn[0] ? streamsIn[0].y0 - 48 : 16);
    const cornerLeft = root.querySelector("[data-shf='corner-left']");
    const cornerRight = root.querySelector("[data-shf='corner-right']");
    if (cornerLeft) {
      cornerLeft.style.top = `${labelTop}px`;
      cornerLeft.style.left = `${sidePad}px`;
      cornerLeft.style.display = "flex";
    }
    if (cornerRight) {
      cornerRight.style.top = `${labelTop}px`;
      cornerRight.style.right = `${sidePad}px`;
      cornerRight.style.display = "flex";
    }
  }

  const ro = new ResizeObserver(rebuildGeometry);
  if (stageEl) ro.observe(stageEl);
  if (document.fonts?.ready) {
    document.fonts.ready.then(rebuildGeometry);
  }
  rebuildGeometry();

  const ctx = canvas?.getContext("2d");
  const iconPaths = Object.fromEntries(
    Object.keys(ICONS).map((k) => [k, ICONS[k].paths.map((d) => new Path2D(d))])
  );

  let laneOffsets = [0, 137, 274, 411];
  let outOffset = 0;
  let lastNow = performance.now();
  let isVisible = true;

  if (typeof IntersectionObserver !== "undefined" && root) {
    new IntersectionObserver(([entry]) => {
      isVisible = entry.isIntersecting;
      lastNow = performance.now();
    }).observe(root);
  }

  function strokeBezier(pts) {
    ctx.beginPath();
    ctx.moveTo(pts[0][0], pts[0][1]);
    ctx.bezierCurveTo(pts[1][0], pts[1][1], pts[2][0], pts[2][1], pts[3][0], pts[3][1]);
    ctx.stroke();
  }

  function roundedRect(x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }

  function lutX(lut, dist) {
    const maxIdx = lut.length / 3 - 2;
    const i = Math.max(0, Math.min(maxIdx, Math.floor(dist)));
    const f = Math.max(0, Math.min(1, dist - i));
    const s = i * 3;
    return lut[s] + (lut[s + 3] - lut[s]) * f;
  }

  function placeAlongLut(lut, dist, dpr) {
    const maxIdx = lut.length / 3 - 2;
    const i = Math.max(0, Math.min(maxIdx, Math.floor(dist)));
    const f = Math.max(0, Math.min(1, dist - i));
    const s = i * 3;
    const x = lut[s] + (lut[s + 3] - lut[s]) * f;
    const y = lut[s + 1] + (lut[s + 4] - lut[s + 1]) * f;
    const a = lut[s + 2] + (lut[s + 5] - lut[s + 2]) * f;
    const cos = Math.cos(a) * dpr;
    const sin = Math.sin(a) * dpr;
    ctx.setTransform(cos, sin, -sin, cos, (x + PAD) * dpr, (y + PAD) * dpr);
  }

  function drawFrame(now) {
    const dt = Math.min(0.05, Math.max(0, (now - lastNow) / 1000));
    lastNow = now;

    if (model && ctx && isVisible) {
      const { w, h, narrow, fontSize, iconSize, streamsIn, outPts, outRun } = model;
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      const cw = Math.round((w + PAD * 2) * dpr);
      const ch = Math.round((h + PAD * 2) * dpr);
      if (canvas.width !== cw || canvas.height !== ch) {
        canvas.width = cw;
        canvas.height = ch;
      }

      const speed = SPEED * (narrow ? 0.72 : 1);
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, cw, ch);
      ctx.setTransform(dpr, 0, 0, dpr, PAD * dpr, PAD * dpr);
      ctx.lineCap = "round";
      ctx.lineJoin = "round";

      // 1. Incoming thin guide curves
      ctx.strokeStyle = LINE_COLOR;
      ctx.lineWidth = narrow ? 1.1 : 1.25;
      ctx.globalAlpha = narrow ? 0.34 : 0.28;
      for (const st of streamsIn) strokeBezier(st.pts);

      // 2. Lane labels + dots
      if (!narrow) {
        ctx.font = `500 12px ${FONT_FAMILY}`;
        ctx.textAlign = "left";
        for (const st of streamsIn) {
          ctx.globalAlpha = 1;
          ctx.fillStyle = LABEL_COLOR;
          ctx.fillText(st.label, st.sx, st.y0 - 16);
          ctx.globalAlpha = 0.7;
          ctx.fillStyle = LINE_COLOR;
          ctx.beginPath();
          ctx.arc(st.sx, st.y0, 2.5, 0, Math.PI * 2);
          ctx.fill();
        }
      }

      // 3. Outgoing bright light-blue/white curve
      ctx.globalAlpha = 1;
      ctx.strokeStyle = ACCENT_LINE;
      ctx.lineWidth = narrow ? 1.75 : 2;
      strokeBezier(outPts);

      // 4. Incoming hack-attempt glyphs & icons
      ctx.font = `500 ${fontSize}px ${FONT_FAMILY}`;
      ctx.textAlign = "center";
      streamsIn.forEach(({ run }, idx) => {
        if (!reducedMotion) laneOffsets[idx] = (laneOffsets[idx] + speed * dt) % run.unit;
        let cursor = run.len + laneOffsets[idx];
        for (let g = run.glyphs.length - 1; g >= 0; g--) {
          const item = run.glyphs[g];
          cursor -= item.width;
          const mid = cursor + item.width / 2;
          if (mid < 0 || mid > run.len) continue;
          const gx = lutX(run.lut, mid);
          const edgeFade = narrow ? Math.min(1, Math.max(0, (gx - 4) / 26)) : 1;
          const fade = narrow
            ? Math.max(0, Math.min(1, (run.len - mid - 24) / 42)) * edgeFade
            : Math.max(0, Math.min(1, (run.len - mid - 60) / 180)) * Math.min(1, mid / 60);
          if (fade <= 0) continue;

          ctx.globalAlpha = 0.92 * fade;
          placeAlongLut(run.lut, mid, dpr);
          if (item.icon) {
            roundedRect(-iconSize / 2, -iconSize / 2, iconSize, iconSize, narrow ? 4 : 5);
            ctx.fillStyle = ACCENT_LINE;
            ctx.globalAlpha = 0.14 * fade;
            ctx.fill();
            ctx.globalAlpha = 0.45 * fade;
            ctx.strokeStyle = ACCENT_LINE;
            ctx.lineWidth = 1;
            ctx.stroke();
            ctx.globalAlpha = 0.92 * fade;
            ctx.transform((iconSize * 0.66) / 24, 0, 0, (iconSize * 0.66) / 24, -iconSize * 0.33, -iconSize * 0.33);
            ctx.strokeStyle = TEXT_COLOR;
            ctx.lineWidth = 2.2;
            for (const r of ICONS[item.icon].rects) {
              roundedRect(...r);
              ctx.stroke();
            }
            for (const p of iconPaths[item.icon]) ctx.stroke(p);
          } else if (item.char && item.char !== " ") {
            ctx.fillStyle = LABEL_COLOR;
            ctx.fillText(item.char, 0, narrow ? 3.5 : 5);
          }
        }
      });

      // 5. Outgoing verified safe execution stream
      if (!reducedMotion) outOffset = (outOffset + speed * dt) % outRun.unit;
      let outCursor = outOffset - outRun.unit;
      ctx.fillStyle = TEXT_COLOR;
      for (const item of outRun.glyphs) {
        const mid = outCursor + item.width / 2;
        outCursor += item.width;
        if (mid < 0 || mid > outRun.len || !item.char || item.char === " ") continue;
        const gx = lutX(outRun.lut, mid);
        const fade = narrow
          ? Math.min(1, Math.max(0, mid / 22)) * Math.min(1, Math.max(0, (w - 4 - gx) / 26))
          : 1;
        if (fade <= 0) continue;
        ctx.globalAlpha = fade;
        placeAlongLut(outRun.lut, mid, dpr);
        ctx.fillText(item.char, 0, narrow ? -9 : -12);
      }

      ctx.setTransform(dpr, 0, 0, dpr, PAD * dpr, PAD * dpr);
    }

    if (!reducedMotion) requestAnimationFrame(drawFrame);
  }

  requestAnimationFrame(drawFrame);
}

function enforceSolTumTitle() {
  const TARGET = "SolTum — Post-Quantum, Ready.";
  if (document.title.includes("Tessel") || document.title.includes("Build your operations")) document.title = TARGET;
  const titleEl = document.querySelector("title");
  if (titleEl && typeof MutationObserver !== "undefined") {
    new MutationObserver(() => {
      if (document.title.includes("Tessel") || document.title.includes("Build your operations")) document.title = TARGET;
    }).observe(titleEl, { childList: true, characterData: true, subtree: true });
  }
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", () => {
    enforceSolTumTitle();
    initHeroFlow();
  });
} else {
  enforceSolTumTitle();
  initHeroFlow();
}
