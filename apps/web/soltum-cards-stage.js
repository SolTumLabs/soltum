/**
 * SolTum Cards Dashboard Stage (Metrivo Scroll-Tilt Engine)
 * - Mounts right after the 3rd section (`[data-framer-name="The Stack"]`) in index.html.
 * - Uses Metrivo's exact scroll-linked 3D spring parameters:
 *   perspective(1400px), rotateX(18deg -> 0deg | 10deg mobile), scale(0.9 -> 1),
 *   transform-origin: 50% 0%, spring(stiffness: 140, damping: 26, mass: 0.4).
 * - Embeds live `/cards` UI inside a lazy-loaded scaled iframe and opens `/cards` on click.
 * - Strictly monochrome buttons/pills (<RULE[user_global]>).
 */
const STYLE_ID = "soltum-cards-stage-style";
const SECTION_ID = "soltum-cards-stage";

function injectStyles() {
  if (document.getElementById(STYLE_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_ID;
  style.textContent = `
    #${SECTION_ID} {
      position: relative;
      width: 100%;
      background: #FFFFFF;
      padding: 88px 24px 96px;
      box-sizing: border-box;
      border-top: 1px solid rgba(11, 11, 13, 0.08);
      font-family: "Inter Tight", "Inter", system-ui, -apple-system, sans-serif;
      color: #0B0B0D;
      overflow: hidden;
    }
    #${SECTION_ID} .scs-inner {
      max-width: 1200px;
      margin: 0 auto;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 40px;
    }
    #${SECTION_ID} .scs-header {
      display: flex;
      flex-direction: column;
      align-items: center;
      text-align: center;
      gap: 16px;
      max-width: 680px;
    }
    #${SECTION_ID} .scs-badge {
      display: inline-flex;
      align-items: center;
      gap: 8px;
      padding: 6px 12px;
      border-radius: 999px;
      background: #141418;
      border: 1px solid #26262E;
      color: #FFFFFF;
      font-family: "Martian Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 11px;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      opacity: 0;
      transform: translateY(8px);
      transition: opacity 0.7s cubic-bezier(0.22, 1, 0.36, 1), transform 0.7s cubic-bezier(0.22, 1, 0.36, 1);
    }
    #${SECTION_ID}.scs-visible .scs-badge {
      opacity: 1;
      transform: translateY(0);
    }
    #${SECTION_ID} .scs-badge-num {
      color: #A1A1AA;
    }
    #${SECTION_ID} .scs-title {
      margin: 0;
      font-size: clamp(32px, 4.4vw, 52px);
      line-height: 1.08;
      letter-spacing: -0.03em;
      font-weight: 500;
      color: #0B0B0D;
    }
    #${SECTION_ID} .scs-word {
      display: inline-block;
      opacity: 0.001;
      filter: blur(4px);
      transform: translateY(10px);
      transition:
        opacity 0.8s cubic-bezier(0.22, 1, 0.36, 1),
        filter 0.8s cubic-bezier(0.22, 1, 0.36, 1),
        transform 0.8s cubic-bezier(0.22, 1, 0.36, 1);
      will-change: opacity, filter, transform;
    }
    #${SECTION_ID}.scs-visible .scs-word {
      opacity: 1;
      filter: blur(0px);
      transform: translateY(0);
    }
    #${SECTION_ID} .scs-sub {
      margin: 0;
      font-size: 17px;
      line-height: 1.5;
      color: #525560;
      max-width: 520px;
    }
    #${SECTION_ID} .scs-band {
      width: 100%;
      max-width: 1160px;
      transform-origin: 50% 0%;
      will-change: transform;
    }
    #${SECTION_ID} .scs-frame {
      position: relative;
      width: 100%;
      aspect-ratio: 1280 / 740;
      max-height: 680px;
      border-radius: 32px;
      border: 1px solid rgba(11, 11, 13, 0.12);
      background: #FFFFFF;
      box-shadow:
        0 28px 64px rgba(11, 11, 13, 0.10),
        0 6px 18px rgba(11, 11, 13, 0.05);
      overflow: hidden;
      contain: layout style paint;
      transform: translateZ(0);
    }
    #${SECTION_ID} .scs-iframe {
      position: absolute;
      top: 0;
      left: 0;
      width: 1280px;
      height: 740px;
      border: 0;
      pointer-events: none;
      transform-origin: 0 0;
      backface-visibility: hidden;
      background: #FFFFFF;
    }
    #${SECTION_ID} .scs-overlay {
      position: absolute;
      inset: 0;
      z-index: 5;
      display: flex;
      align-items: flex-end;
      justify-content: flex-end;
      padding: 20px;
      text-decoration: none;
      background: linear-gradient(180deg, transparent 78%, rgba(20, 20, 24, 0.06) 100%);
      transition: background 0.25s ease;
      cursor: pointer;
    }
    #${SECTION_ID} .scs-overlay:hover {
      background: linear-gradient(180deg, transparent 65%, rgba(20, 20, 24, 0.12) 100%);
    }
    #${SECTION_ID} .scs-cta {
      display: inline-flex;
      align-items: center;
      gap: 8px;
      padding: 10px 16px;
      border-radius: 999px;
      background: #141418;
      border: 1px solid #26262E;
      color: #FFFFFF;
      font-size: 13px;
      font-weight: 500;
      letter-spacing: -0.01em;
      box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
      transition: transform 0.2s ease, background 0.2s ease, color 0.2s ease;
    }
    #${SECTION_ID} .scs-overlay:hover .scs-cta {
      background: #FFFFFF;
      color: #000000;
      transform: translateY(-2px);
    }
    @media (max-width: 809.98px), (display-mode: standalone) and (max-width: 809.98px) {
      #${SECTION_ID} {
        padding: 40px 14px 48px;
      }
      #${SECTION_ID} .scs-inner {
        gap: 24px;
      }
      #${SECTION_ID} .scs-header {
        gap: 10px;
      }
      #${SECTION_ID} .scs-title {
        font-size: clamp(26px, 7.2vw, 34px);
      }
      #${SECTION_ID} .scs-sub {
        font-size: 14px;
        line-height: 1.45;
        max-width: 320px;
      }
      #${SECTION_ID} .scs-band {
        max-width: 360px;
      }
      #${SECTION_ID} .scs-frame {
        border-radius: 20px;
        aspect-ratio: 412 / 540;
        max-height: 490px;
      }
      #${SECTION_ID} .scs-iframe {
        width: 412px;
        height: 540px;
      }
      #${SECTION_ID} .scs-overlay {
        padding: 12px;
      }
      #${SECTION_ID} .scs-cta {
        padding: 8px 12px;
        font-size: 12px;
      }
    }
  `;
  document.head.appendChild(style);
}

function buildSection() {
  const sec = document.createElement("section");
  sec.id = SECTION_ID;
  sec.setAttribute("aria-label", "SolTum Smart Vault Dashboard Preview");

  const words = ["One", "calm", "vault", "for", "every", "wallet."];
  const titleHtml = words
    .map(
      (w, i) =>
        `<span class="scs-word" style="transition-delay:${50 + i * 45}ms">${w}</span>`
    )
    .join(" ");

  sec.innerHTML = `
    <div class="scs-inner">
      <div class="scs-header">
        <span class="scs-badge"><span class="scs-badge-num">00</span><span>Smart Vault</span></span>
        <h2 class="scs-title">${titleHtml}</h2>
        <p class="scs-sub">Your shielded balance, post-quantum guards, and live Solana telemetry in one place. Click to launch.</p>
      </div>
      <div class="scs-band">
        <div class="scs-frame">
          <iframe
            class="scs-iframe"
            src="/cards"
            loading="lazy"
            tabindex="-1"
            title="SolTum Quantum Bento Cards Dashboard"
          ></iframe>
          <a class="scs-overlay" href="/cards" aria-label="Open SolTum Smart Vault Cards">
            <span class="scs-cta">Open Smart Vault <span aria-hidden="true">&#8599;</span></span>
          </a>
        </div>
      </div>
    </div>
  `;

  // Scale internal /cards viewport cleanly (desktop 1280x740 vs phone/PWA 412x540)
  const frame = sec.querySelector(".scs-frame");
  const iframe = sec.querySelector(".scs-iframe");
  const syncIframeScale = () => {
    if (!frame || !iframe) return;
    const isMobile = window.innerWidth < 810;
    const baseW = isMobile ? 412 : 1280;
    const baseH = isMobile ? 540 : 740;
    iframe.style.width = `${baseW}px`;
    iframe.style.height = `${baseH}px`;
    const w = frame.clientWidth || (isMobile ? 350 : 1160);
    const scale = w / baseW;
    iframe.style.transform = `scale(${scale})`;
    frame.style.height = `${Math.round(baseH * scale)}px`;
  };
  if (typeof ResizeObserver !== "undefined") {
    new ResizeObserver(syncIframeScale).observe(frame);
  }
  window.addEventListener("resize", syncIframeScale, { passive: true });
  requestAnimationFrame(syncIframeScale);

  // Header appear observer
  if (typeof IntersectionObserver !== "undefined") {
    const io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          if (e.isIntersecting) {
            sec.classList.add("scs-visible");
            io.disconnect();
            break;
          }
        }
      },
      { threshold: 0.18 }
    );
    io.observe(sec);
  } else {
    sec.classList.add("scs-visible");
  }

  // Smooth scroll-driven 3D tilt (critically-damped lerp, zero overshoot/bounce)
  const band = sec.querySelector(".scs-band");
  const reduced =
    window.matchMedia &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  let current = reduced ? 1 : 0;
  let target = reduced ? 1 : 0;
  let rafId = 0;
  let lastTs = 0;

  const computeTarget = () => {
    const vh = window.innerHeight || 800;
    const rect = sec.getBoundingClientRect();
    const raw = (vh - rect.top) / Math.max(200, vh * 0.78);
    return Math.max(0, Math.min(1, raw));
  };

  const applyTransform = (p) => {
    if (!band) return;
    const startTilt = window.innerWidth < 810 ? 10 : 18;
    const tilt = reduced ? 0 : startTilt * (1 - p);
    const scale = reduced ? 1 : 0.9 + 0.1 * p;
    band.style.transform = `perspective(1400px) rotateX(${tilt.toFixed(2)}deg) scale(${scale.toFixed(4)})`;
  };

  const tick = (ts) => {
    const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
    lastTs = ts;
    target = computeTarget();
    const alpha = 1 - Math.exp(-12 * dt);
    current += (target - current) * alpha;
    if (Math.abs(target - current) < 0.0008) {
      current = target;
      applyTransform(current);
      rafId = 0;
      lastTs = 0;
      return;
    }
    applyTransform(current);
    rafId = requestAnimationFrame(tick);
  };

  const onScroll = () => {
    if (reduced) {
      applyTransform(1);
      return;
    }
    target = computeTarget();
    if (!rafId) {
      lastTs = 0;
      rafId = requestAnimationFrame(tick);
    }
  };

  current = reduced ? 1 : computeTarget();
  applyTransform(current);
  window.addEventListener("scroll", onScroll, { passive: true });
  window.addEventListener(
    "resize",
    () => {
      syncIframeScale();
      onScroll();
    },
    { passive: true }
  );

  return sec;
}

function mountBeforeStack() {
  injectStyles();
  const stack = document.querySelector('[data-framer-name="The Stack"]');
  if (!stack || !stack.parentNode) return false;
  const existing = document.getElementById(SECTION_ID);
  if (existing && stack.previousElementSibling === existing) return true;
  const sec = existing || buildSection();
  stack.before(sec);
  return true;
}

function init() {
  mountBeforeStack();
  const main = document.getElementById("main");
  if (main && typeof MutationObserver !== "undefined") {
    let timer = 0;
    const obs = new MutationObserver(() => {
      clearTimeout(timer);
      timer = setTimeout(mountBeforeStack, 80);
    });
    obs.observe(main, { childList: true, subtree: true });
  }
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", init);
} else {
  init();
}
