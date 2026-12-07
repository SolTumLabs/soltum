/**
 * Deterministic, boundary-safe text-only sync for the original Tessel Framer export.
 * Keeps 100% of Tessel's HTML, CSS, Framer runtime, animations, and cards intact.
 * Usage: node apply-copy.mjs
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const mapPath = path.join(__dirname, "soltum-copy-map.json");
const copyMap = JSON.parse(fs.readFileSync(mapPath, "utf8"));

const targets = [
  "index.html",
  "contact/index.html",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/zIvL6eTuC1xRqOcAxNFMl22k7y0eAGp-jSvlx3Cfn1k.CXgzUjnD.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/X20BPr7AOW5hr2W0SbqOi_n_Pm1bYcG5nob7yOZqo34.pZuwwN8T.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/hvHzWfQZ2zyC82huBDUvBzhPQY2pH-4WcUmej7QYPgU.B2uV7Z_b.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/tCPKik9O98KEvgWBu7iBsZkLdu5TAozk4Wx4Fgc208k.DjNUdrL9.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/FO0zxcWLpaSmoFnsXwQMnN9lqhjkpWeoNxStWtBC8kY.D0bJERsA.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/6GjfihWkTHVhpmVF4r3aPWzozkHUuUzyDE373GZlu28.C8k1qiUn.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/T9p5xfchd6pSeekz37_RyVV0d1zOpLewPW3lPRodR0U.VrpLQLsa.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/6W-HiWdOYHjmOOAkkz4pMe6Na3yGrp700uBjpHp2sew.GlgVNsak.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/39rzN4R3U1_Hzw8My6OY3fbpT2TUzWf57If9bmdCrEw.1yQqClNV.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/dXbvAczZ5L3TV4Nd7Q1tyBNdAXCxPJ6cVXEIeB4Iyt4.BgiX1eMS.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/ezwRg3tR3Wwc-cSKUCHvCQ5lhJTpwj29fxyZg-EIdfw.KkNI805A.mjs",
  "assets/framerusercontent.com/sites/397iO0EwKq7R9qknVXjBDH/toplevel-deps.B6ohfYgV.mjs",
];

const backupDir = path.join(__dirname, ".originals");
if (!fs.existsSync(backupDir)) {
  fs.mkdirSync(backupDir, { recursive: true });
}

const rules = [...copyMap.replacements].sort((a, b) => b.from.length - a.from.length);

function escapeRegExp(s) {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function rewriteSoltumNavigation(html) {
  // Normalize "../" route prefixes (e.g. in contact/index.html) without touching "../assets/"
  html = html
    .replace(/href="\.\.\/(overview\/|product\/|integrations\/|integrations\/postgres\/|pricing\/|about\/|careers\/|careers\/senior-product-engineer-runtime\/|contact\/|blog\/|blog\/how-we-trace-two-billion-runs-a-month\/|design-system\/|404\/)"/g, 'href="$1"')
    .replace(/href="\.\.\/"/g, 'href="./"');

  // 1. Logo (header + footer): always open homepage "/" instead of "overview/"
  html = html
    .replace(/aria-label="Tessel home"/g, 'aria-label="SolTum home"')
    .replace(/<a class="tsl-logo" aria-label="SolTum home" href="[^"]*">/g, '<a class="tsl-logo" aria-label="SolTum home" href="/">')
    .replace(/<a href="[^"]*" aria-label="SolTum home" class="tsl-logo"/g, '<a href="/" aria-label="SolTum home" class="tsl-logo"');

  // 2. Top-right action links: Explorer (/explore) & Dashboard (/dashboard)
  html = html.replace(
    /<a class="tsl-nav_signin" href="[^"]*">[^<]*<\/a>/g,
    '<a class="tsl-nav_signin" href="/explore">Explorer</a>'
  );
  html = html.replace(
    /<a class="tsl-btn" href="[^"]*">[^<]*(<svg[\s\S]*?<\/svg>)?<\/a>/g,
    (_m, svg) => `<a class="tsl-btn" href="/dashboard">Dashboard${svg || ""}</a>`
  );

  // 3. Desktop dropdown: Product
  html = html.replace(
    /(<div class="tsl-dd_panel" data-panel="product"[\s\S]*?<div class="tsl-dd_col">[\s\S]*?<div class="tsl-dd_label">[\s\S]*?<\/svg>)[^<]*(<\/div>)([\s\S]*?)(<a class="tsl-dd_feature"[\s\S]*?<\/a><\/div>)/g,
    (_m, labelPrefix, labelEnd) => {
      const linkAttrs = (href, title, text, icon) =>
        `<a class="tsl-dd_link" href="${href}" tabindex="-1"><span class="tsl-dd_tile">${icon}</span><span class="tsl-dd_copy"><span class="tsl-dd_title">${title}</span><span class="tsl-dd_text">${text}</span></span></a>`;
      const iVault = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M8 2 14 5 8 8 2 5Z"/><path d="m2 8 6 3 6-3M2 11l6 3 6-3"/></svg>`;
      const iExplore = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><circle cx="4" cy="12" r="1.8"/><circle cx="12" cy="4" r="1.8"/><path d="M5.3 10.7 10.7 5.3"/></svg>`;
      const iStack = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2.5" y="2.5" width="4.5" height="4.5"/><rect x="9" y="2.5" width="4.5" height="4.5"/><rect x="2.5" y="9" width="4.5" height="4.5"/><rect x="9" y="9" width="4.5" height="4.5"/></svg>`;
      const iPricing = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M2.5 11a5.5 5.5 0 0 1 11 0"/><path d="M8 11 10.5 7"/></svg>`;
      const featureSvg = `<svg viewBox="0 0 220 96" aria-hidden="true"><path d="M66 62 l44 -22 l44 22 l-44 22z" fill="#FFFFFF" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M66 62 v14 l44 22 v-14z" fill="#F0F0EE" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M110 84 v14 l44 -22 v-14z" fill="#DFDFDB" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M66 42 l44 -22 l44 22 l-44 22z" fill="#FFFFFF" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M66 42 v14 l44 22 v-14z" fill="#F0F0EE" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M110 64 v14 l44 -22 v-14z" fill="#DFDFDB" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M74 22 l36 -18 l36 18 l-36 18z" fill="#2337FF" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M74 22 v14 l36 18 v-14z" fill="#1827BD" stroke="#0B0B0D" stroke-linejoin="round"/><path d="M110 40 v14 l36 -18 v-14z" fill="#121D91" stroke="#0B0B0D" stroke-linejoin="round"/></svg>`;
      return (
        `${labelPrefix}Product${labelEnd}` +
        linkAttrs("/dashboard", "Vault Dashboard", "Post-quantum wallet, sub-cards, and panic lockdown.", iVault) +
        linkAttrs("/explore", "SolTum Explorer", "Inspect shielded PDAs, WOTS+ transfers, and stealth tx.", iExplore) +
        linkAttrs("/product", "4-Layer Stack", "WOTS+ signatures, shielded PDAs, and zero-gas notes.", iStack) +
        linkAttrs("/pricing", "Plans &amp; Limits", "Vault tiers, fuel tank quotas, and relayer coverage.", iPricing) +
        `</div><a class="tsl-dd_feature" href="/dashboard" tabindex="-1">${featureSvg}<span><span class="tsl-dd_tag"><span class="tsl-dd_dot"></span>SolTum Vault</span><span class="tsl-dd_title">Quantum-Safe Solana</span><span class="tsl-dd_text">Send SOL, lock sub-wallets, and trigger break-glass defense.</span></span></a></div>`
      );
    }
  );

  // 4. Desktop dropdown: Protocol (data-panel="company")
  html = html.replace(
    /(<div class="tsl-dd_panel" data-panel="company"[\s\S]*?<div class="tsl-dd_col">[\s\S]*?<div class="tsl-dd_label">[\s\S]*?<\/svg>)[^<]*(<\/div>)[\s\S]*?<\/div><\/div>/g,
    (_m, labelPrefix, labelEnd) => {
      const linkAttrs = (href, title, text, icon) =>
        `<a class="tsl-dd_link" href="${href}" tabindex="-1"><span class="tsl-dd_tile">${icon}</span><span class="tsl-dd_copy"><span class="tsl-dd_title">${title}</span><span class="tsl-dd_text">${text}</span></span></a>`;
      const iInt = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M8 1.5 13.5 4.6v6.8L8 14.5 2.5 11.4V4.6Z"/><path d="M2.5 4.6 8 7.7l5.5-3.1M8 7.7v6.8"/></svg>`;
      const iArch = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2" y="5" width="12" height="8.5"/><path d="M6 5V3h4v2M2 9h12"/></svg>`;
      const iFace = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><circle cx="8" cy="8" r="5.5"/><path d="M5.5 6.5h.01M10.5 6.5h.01M6 10.5c.6.6 3.4.6 4 0"/></svg>`;
      const iContact = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2" y="3.5" width="12" height="9"/><path d="m2.5 4 5.5 4.2L13.5 4"/></svg>`;
      return (
        `${labelPrefix}Protocol${labelEnd}` +
        linkAttrs("/integrations", "Integrations", "Solana RPC, Phantom, and Fuel Tank relayer setup.", iInt) +
        linkAttrs("/about", "Architecture", "How WOTS+ and shielded PDAs protect Solana state.", iArch) +
        linkAttrs("/face", "Biometric Face", "Interactive 2D liquid telemetry identity surface.", iFace) +
        linkAttrs("/contact/", "Contact", "Reach the SolTum engineering and security team.", iContact) +
        `</div></div>`
      );
    }
  );

  // 5. Desktop dropdown: Resources (data-panel="resources")
  html = html.replace(
    /(<div class="tsl-dd_panel" data-panel="resources"[\s\S]*?<div class="tsl-dd_col">[\s\S]*?<div class="tsl-dd_label">[\s\S]*?<\/svg>)[^<]*(<\/div>)[\s\S]*?<a class="tsl-dd_feature"[\s\S]*?<\/a><\/div>/g,
    (_m, labelPrefix, labelEnd) => {
      const linkAttrs = (href, title, text, icon) =>
        `<a class="tsl-dd_link" href="${href}" tabindex="-1"><span class="tsl-dd_tile">${icon}</span><span class="tsl-dd_copy"><span class="tsl-dd_title">${title}</span><span class="tsl-dd_text">${text}</span></span></a>`;
      const cubeLabel = `<svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 .8 10.6 3.4 6 6 1.4 3.4Z" fill="#2337FF"/><path d="M1.4 3.4V8.6L6 11.2V6M10.6 3.4V8.6L6 11.2" fill="none" stroke="#0B0B0D" stroke-width="1"/></svg>`;
      const iDoc = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M3.5 2h6l3 3v9h-9z"/><path d="M9.5 2v3h3M6 8.5h4M6 11h3"/></svg>`;
      const iShield = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2.5" y="2.5" width="11" height="11"/><path d="M5 5.5h6M5 8h6M5 10.5h3.5"/></svg>`;
      const iGrid = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="2.5" y="2.5" width="5" height="5"/><rect x="8.5" y="2.5" width="5" height="5" fill="currentColor"/><rect x="2.5" y="8.5" width="5" height="5" fill="currentColor" fill-opacity=".35"/><rect x="8.5" y="8.5" width="5" height="5"/></svg>`;
      const iDash = `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M3 13V6l5-3 5 3v7z"/><path d="M6.5 13V9.5h3V13"/></svg>`;
      const homeFeatureSvg = `<svg viewBox="0 0 220 96" aria-hidden="true"><rect x="30" y="18" width="46" height="58" fill="#FFFFFF" stroke="#0B0B0D"/><rect x="36" y="26" width="34" height="14" fill="#2337FF"/><rect x="36" y="45" width="34" height="6" fill="#E8E8E4"/><rect x="36" y="55" width="24" height="6" fill="#E8E8E4"/><rect x="86" y="12" width="48" height="72" fill="#FFFFFF" stroke="#0B0B0D"/><rect x="92" y="20" width="36" height="18" fill="#0B0B0D"/><rect x="92" y="44" width="36" height="8" fill="#2337FF"/><rect x="92" y="58" width="26" height="6" fill="#E8E8E4"/><rect x="144" y="20" width="46" height="56" fill="#FFFFFF" stroke="#0B0B0D"/><rect x="150" y="28" width="34" height="14" fill="#E8E8E4"/><rect x="150" y="48" width="34" height="8" fill="#2337FF"/></svg>`;
      return (
        `${labelPrefix}Read${labelEnd}` +
        linkAttrs("/blog", "Research &amp; Notes", "Post-quantum cryptography notes and protocol updates.", iDoc) +
        linkAttrs("/careers", "Security Proofs", "Formal verification, threat models, and key rotation.", iShield) +
        `</div><div class="tsl-dd_col"><div class="tsl-dd_label">${cubeLabel}Resources</div>` +
        linkAttrs("/explore", "Live Explorer", "Real-time shielded commitments and WOTS+ proofs.", iGrid) +
        linkAttrs("/dashboard", "Open Dashboard", "Manage your vault, sub-cards, and panic controls.", iDash) +
        `</div><a class="tsl-dd_feature" href="/" tabindex="-1">${homeFeatureSvg}<span><span class="tsl-dd_tag"><span class="tsl-dd_dot"></span>Homepage</span><span class="tsl-dd_title">SolTum Protocol</span><span class="tsl-dd_text">Explore the full post-quantum execution flow.</span></span></a></div>`
      );
    }
  );

  // 6. Mobile drawer links inside .tsl-nav_panel-inner
  const mLinkMap = {
    'href="product/"': 'href="/dashboard"',
    'href="integrations/"': 'href="/explore"',
    'href="integrations/postgres/"': 'href="/product"',
    'href="pricing/"': 'href="/pricing"',
    'href="about/"': 'href="/integrations"',
    'href="careers/"': 'href="/about"',
    'href="careers/senior-product-engineer-runtime/"': 'href="/face"',
    'href="contact/"': 'href="/contact/"',
    'href="blog/"': 'href="/blog"',
    'href="blog/how-we-trace-two-billion-runs-a-month/"': 'href="/careers"',
    'href="design-system/"': 'href="/explore"',
    'href="404/"': 'href="/dashboard"',
    'href="overview/"': 'href="/"',
  };
  html = html.replace(/<div class="tsl-nav_panel"[\s\S]*?<\/div><\/div><\/div><\/div>/g, (panel) => {
    let out = panel;
    out = out
      .replace(/(<a class="tsl-dd_mlink" href="product\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Vault Dashboard$2")
      .replace(/(<a class="tsl-dd_mlink" href="integrations\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1SolTum Explorer$2")
      .replace(/(<a class="tsl-dd_mlink" href="integrations\/postgres\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$14-Layer Stack$2")
      .replace(/(<a class="tsl-dd_mlink" href="pricing\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Plans &amp; Limits$2")
      .replace(/(<a class="tsl-dd_mlink" href="about\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Integrations$2")
      .replace(/(<a class="tsl-dd_mlink" href="careers\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Architecture$2")
      .replace(/(<a class="tsl-dd_mlink" href="careers\/senior-product-engineer-runtime\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Biometric Face$2")
      .replace(/(<a class="tsl-dd_mlink" href="contact\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Contact$2")
      .replace(/(<a class="tsl-dd_mlink" href="blog\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Research &amp; Notes$2")
      .replace(/(<a class="tsl-dd_mlink" href="blog\/how-we-trace-two-billion-runs-a-month\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Security Proofs$2")
      .replace(/(<a class="tsl-dd_mlink" href="design-system\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Live Explorer$2")
      .replace(/(<a class="tsl-dd_mlink" href="404\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Open Dashboard$2")
      .replace(/(<a class="tsl-dd_mlink" href="overview\/"[\s\S]*?<span>)[^<]*(<\/span><\/a>)/g, "$1Homepage$2");
    for (const [k, v] of Object.entries(mLinkMap)) {
      out = out.split(k).join(v);
    }
    return out;
  });

  // 7. On-page CTA buttons (outside navbar, e.g. class="tsl-btn   " or "tsl-btn is-secondary  ")
  html = html
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">Inspect Solscan Risk(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/dashboard">Open Dashboard${svg || ""}</a>`)
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">See 4-layer stack(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/product">See 4-Layer Stack${svg || ""}</a>`)
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">Back to Stack(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/dashboard">Create Free Vault${svg || ""}</a>`)
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">Start 14-day trial(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/dashboard">Launch Quantum Vault${svg || ""}</a>`)
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">Email SolTum(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/contact/">Contact Team${svg || ""}</a>`)
    .replace(/<a class="tsl-btn([^"]*)" href="[^"]*">Open Explorer(<svg[\s\S]*?<\/svg>)?<\/a>/g, (_m, cls, svg) => `<a class="tsl-btn${cls}" href="/explore">Open Explorer${svg || ""}</a>`);

  // 8. Footer links (.tsl-flinks) & remaining route hrefs: ensure clean real routes (no overview/ or 404/)
  html = html
    .replace(/href="\.\/"/g, 'href="/"')
    .replace(/href="product\/"/g, 'href="/product"')
    .replace(/href="integrations\/"/g, 'href="/integrations"')
    .replace(/href="pricing\/"/g, 'href="/pricing"')
    .replace(/href="contact\/"/g, 'href="/contact/"')
    .replace(/href="about\/"/g, 'href="/about"')
    .replace(/href="careers\/"/g, 'href="/careers"')
    .replace(/href="blog\/"/g, 'href="/blog"')
    .replace(/href="overview\/"/g, 'href="/explore"')
    .replace(/href="404\/"/g, 'href="/dashboard"')
    .replace(/(<a href="\/explore">)(?:Overview|Explorer)(<\/a>)/g, "$1Explorer$2")
    .replace(/(<a href="\/dashboard">)404(<\/a>)/g, "$1Dashboard$2")
    .replace(/<a href="\/contact\/">Explorer<\/a>/g, '<a href="/contact/">Contact</a>')
    .replace(/<a href="\/about">4-Layer Stack<\/a>/g, '<a href="/about">Architecture</a>')
    .replace(/<a href="\/careers">Easy Examples<\/a>/g, '<a href="/careers">Security</a>')
    .replace(/<a href="\/blog">FAQ<\/a>/g, '<a href="/blog">Research</a>')
    .replace(/<a href="\/blog">SolTum Chain<\/a>/g, '<a href="/face">Biometric Face</a>');

  return html;
}

const SOLANA_ICON_DATA_URI =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Ccircle cx='12' cy='12' r='12' fill='%23141418'/%3E%3Cpath d='M7.2 15.1a.5.5 0 0 1 .35-.15h9.1a.25.25 0 0 1 .18.43l-1.8 1.8a.5.5 0 0 1-.35.15H5.58a.25.25 0 0 1-.18-.43l1.8-1.8zm0-6.2a.5.5 0 0 1 .35-.15h9.1a.25.25 0 0 1 .18.43l-1.8 1.8a.5.5 0 0 1-.35.15H5.58a.25.25 0 0 1-.18-.43l1.8-1.8zm9.45 3.1a.5.5 0 0 0-.35-.15H7.2a.25.25 0 0 0-.18.43l1.8 1.8a.5.5 0 0 0 .35.15h9.1a.25.25 0 0 0 .18-.43l-1.8-1.8z' fill='%23FFFFFF'/%3E%3C/svg%3E";

const ASSET_SWAPS = [
  [
    "assets/y4pdgnepgswqffpt.public.blob.vercel-storage.com/media/5a8fe6df-024d-4c89-8b1a-570e37bcbe89/2153vn59",
    SOLANA_ICON_DATA_URI,
  ],
  [
    "https://y4pdgnepgswqffpt.public.blob.vercel-storage.com/media/5a8fe6df-024d-4c89-8b1a-570e37bcbe89/2153vn59",
    SOLANA_ICON_DATA_URI,
  ],
  ["https://www.flowmance.com", "https://solana.com"],
  ["https://flowmance.com", "https://solana.com"],
];

for (const rel of targets) {
  const fullPath = path.join(__dirname, rel);
  const backupPath = path.join(backupDir, rel.replace(/\//g, "__"));

  if (!fs.existsSync(backupPath)) {
    fs.copyFileSync(fullPath, backupPath);
  }

  let content = fs.readFileSync(backupPath, "utf8");

  if (rel === "contact/index.html") {
    content = content.replace(/<title>[\s\S]*?<\/title>/, `<title>Contact — SolTum</title>`);
    const hideCss = copyMap.hideSelectors
      .map((s) => `${s} { display: none !important; }`)
      .join(" ");
    const contactStyle = `<style id="soltum-clean-overrides">${hideCss}\na[href*="lemonsqueezy"]{display:none!important}\n.tsl-soc a[href="#"], a[href="#"]{opacity:0.42!important;pointer-events:none!important;cursor:default!important}</style>`;
    content = content.replace("</head>", `${contactStyle}\n</head>`);
    content = content
      .replace(/mailto:sales@tessel\.io/g, "mailto:help.soltum@gmail.com")
      .replace(/mailto:support@tessel\.io/g, "mailto:help.soltum@gmail.com")
      .replace(/mailto:press@tessel\.io/g, "#")
      .replace(/security@tessel\.io/g, "help.soltum@gmail.com");
    for (const { from, to } of rules) {
      if (!from) continue;
      const rx = new RegExp(`(>[^<]*?)${escapeRegExp(from)}([^<]*?<)`, "g");
      content = content.replace(rx, `$1${to}$2`);
    }
    content = rewriteSoltumNavigation(content);
  }

  if (rel === "index.html") {
    content = content.replace(/<title>[^<]*<\/title>/, `<title>${copyMap.pageTitle}</title>`);
    content = content.replace(
      /(<meta\s+name="description"\s+content=")[^"]*(")/,
      `$1${copyMap.metaDescription}$2`
    );
    content = content.replace(
      /(<meta\s+property="og:title"\s+content=")[^"]*(")/,
      `$1${copyMap.pageTitle}$2`
    );
    content = content.replace(
      /(<meta\s+property="og:description"\s+content=")[^"]*(")/,
      `$1${copyMap.metaDescription}$2`
    );

    const hideCss = copyMap.hideSelectors
      .map((s) => `${s} { display: none !important; }`)
      .join(" ");

    const heroFlowCss = `
.tsl-soc a[href="#"] { opacity: 0.42 !important; pointer-events: none !important; cursor: default !important; }
#main header {
  position: fixed !important;
  top: 14px !important;
  left: 20px !important;
  right: 20px !important;
  max-width: 1220px !important;
  margin: 0 auto !important;
  border-radius: 18px !important;
  border: 1px solid rgba(11, 11, 13, 0.1) !important;
  box-shadow: 0 10px 28px rgba(11, 11, 13, 0.14) !important;
  overflow: visible !important;
  z-index: 100 !important;
}
#main header .tsl-dd_drop {
  z-index: 200 !important;
}
a[href*="lemonsqueezy"] { display: none !important; }
#soltum-hero-flow {
  position: relative;
  width: 100%;
  min-height: 820px;
  padding: 136px 24px 64px;
  background: radial-gradient(85% 65% at 50% 0%, #2337FF 0%, #1322C4 100%);
  color: #FFFFFF;
  overflow: hidden;
  border-radius: 0 0 28px 28px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.14);
  font-family: "Inter", "Inter Tight", system-ui, -apple-system, sans-serif;
}
#soltum-hero-flow .shf-inner {
  position: relative;
  z-index: 3;
  max-width: 820px;
  margin: 0 auto;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
}
#soltum-hero-flow .shf-eyebrow {
  margin: 0 0 18px;
  font-family: "Martian Mono", ui-monospace, monospace;
  font-size: 11px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #D9E0FF;
}
#soltum-hero-flow .shf-h1 {
  margin: 0;
  font-family: "Fraunces", "Inter", serif;
  font-weight: 400;
  font-size: clamp(2.8rem, 6vw, 4.75rem);
  line-height: 1.02;
  letter-spacing: -0.03em;
  color: #FFFFFF;
}
#soltum-hero-flow .shf-sub {
  margin: 18px auto 0;
  max-width: 600px;
  font-size: 1.05rem;
  line-height: 1.55;
  color: #E8ECFF;
}
#soltum-hero-flow .shf-actions {
  margin-top: 26px;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
}
#soltum-hero-flow .shf-btn-white {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 44px;
  padding: 0 22px;
  background: #FFFFFF;
  color: #000000;
  border: 1px solid #141418;
  border-radius: 999px;
  font-size: 14px;
  font-weight: 600;
  text-decoration: none;
  transition: transform 0.16s ease;
}
#soltum-hero-flow .shf-btn-white:hover { transform: translateY(-1px); }
#soltum-hero-flow .shf-btn-obsidian {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 44px;
  padding: 0 22px;
  background: #141418;
  color: #FFFFFF;
  border: 1px solid #26262E;
  border-radius: 999px;
  font-size: 14px;
  font-weight: 500;
  text-decoration: none;
  transition: transform 0.16s ease, border-color 0.16s ease;
}
#soltum-hero-flow .shf-btn-obsidian:hover { transform: translateY(-1px); border-color: #FFFFFF; }
#soltum-hero-flow .shf-proof {
  margin-top: 20px;
  font-family: "Martian Mono", ui-monospace, monospace;
  font-size: 11px;
  letter-spacing: 0.04em;
  color: #D9E0FF;
}
#soltum-hero-flow .shf-stage {
  position: relative;
  width: 100%;
  max-width: 1380px;
  height: 390px;
  margin: -10px auto 0;
  overflow: visible;
}
#soltum-hero-flow .shf-canvas {
  position: absolute;
  left: -64px;
  top: -64px;
  width: calc(100% + 128px);
  height: calc(100% + 128px);
  pointer-events: none;
}
#soltum-hero-flow .shf-corner {
  position: absolute;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  font-weight: 500;
  color: #D9E0FF;
  white-space: nowrap;
}
#soltum-hero-flow .shf-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  display: inline-block;
}
#soltum-hero-flow .shf-dot-in { background: #93A2FF; }
#soltum-hero-flow .shf-dot-out { background: #FFFFFF; }
#soltum-hero-flow .shf-hub {
  position: absolute;
  transform: translate(-50%, -50%);
}
#soltum-hero-flow .shf-halo {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  border: 1.5px solid #FFFFFF;
  animation: shf-halo 2.4s cubic-bezier(0.22, 1, 0.36, 1) infinite;
}
#soltum-hero-flow .shf-hub-core {
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: #FFFFFF;
  border: 1.5px solid #D9E0FF;
  display: grid;
  place-items: center;
  box-shadow: 0 10px 30px rgba(11, 11, 13, 0.25);
}
#soltum-hero-flow .shf-chip-slot {
  position: absolute;
  transform: translate(-50%, -50%);
  pointer-events: none;
}
#soltum-hero-flow .shf-chip {
  position: absolute;
  left: 0;
  top: 0;
  transform: translate(-50%, -50%);
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 9px 16px;
  border-radius: 999px;
  background: #FFFFFF;
  color: #000000;
  border: 1px solid #26262E;
  font-size: 13.5px;
  font-weight: 500;
  white-space: nowrap;
}
#soltum-hero-flow .shf-chip.is-in {
  animation: shf-chip-in 520ms cubic-bezier(0.22, 1, 0.36, 1) 180ms both;
}
#soltum-hero-flow .shf-chip.is-out {
  animation: shf-chip-out 280ms cubic-bezier(0.64, 0, 0.78, 0) both;
}
@keyframes shf-halo {
  from { opacity: 0.6; scale: 1; }
  to { opacity: 0; scale: 1.45; }
}
@keyframes shf-chip-in {
  from { opacity: 0; translate: 0 10px; filter: blur(2px); }
  to { opacity: 1; translate: 0 0; filter: blur(0); }
}
@keyframes shf-chip-out {
  from { opacity: 1; translate: 0 0; }
  to { opacity: 0; translate: 0 -10px; }
}
@media (max-width: 760px) {
  #main header { top: 10px !important; left: 10px !important; right: 10px !important; border-radius: 14px !important; }
  #soltum-hero-flow { min-height: 710px; padding: 116px 16px 44px; border-radius: 0 0 20px 20px; }
  #soltum-hero-flow .shf-stage { height: 330px; margin-top: 8px; }
  #soltum-hero-flow .shf-chip { padding: 7px 12px; font-size: 12.5px; }
}
`;

    const heroFlowConfigScript = `<script>window.__SOLTUM_HERO_FLOW__ = ${JSON.stringify(copyMap.heroFlow || {})};</script>`;
    const cleanScript = `<style id="soltum-clean-overrides">${hideCss}\n${heroFlowCss}</style>\n${heroFlowConfigScript}
<script>
  (function(){
    function hidePromo(){
      document.querySelectorAll('a, button, div').forEach(function(el){
        if(el.children.length === 0 && (el.textContent === 'Unlock 60+ Templates' || el.textContent === 'Get Free Template')){
          var box = el.closest('div[style*="position: fixed"], div[style*="position:fixed"], a');
          if(box) box.style.setProperty('display','none','important');
        }
      });
    }
    if(document.readyState === 'loading') document.addEventListener('DOMContentLoaded', hidePromo);
    else hidePromo();
    new MutationObserver(hidePromo).observe(document.documentElement, { childList: true, subtree: true });
  })();
</script>`;
    content = content.replace("</head>", `${cleanScript}\n</head>`);

    // Inject Metrivo-style Hero Flow section ABOVE React root ([data-framer-root]) so Tessel's 64-cube Hero becomes Section 2!
    const heroFlowHtml = `
<section id="soltum-hero-flow" aria-label="SolTum Quantum Execution Flow">
  <div class="shf-inner">
    <p class="shf-eyebrow" data-shf="eyebrow"></p>
    <h1 class="shf-h1" data-shf="headline"></h1>
    <p class="shf-sub" data-shf="subhead"></p>
    <div class="shf-actions">
      <a class="shf-btn-white" data-shf="btn1" href="#soltum-cube-hero"></a>
      <a class="shf-btn-obsidian" data-shf="btn2" href="#stack"></a>
    </div>
    <p class="shf-proof" data-shf="proof"></p>
  </div>
  <div class="shf-stage" data-shf="stage">
    <canvas class="shf-canvas" data-shf="canvas" aria-hidden="true"></canvas>
    <div class="shf-corner" data-shf="corner-left"><span class="shf-dot shf-dot-in"></span><span data-shf="before-label"></span></div>
    <div class="shf-corner" data-shf="corner-right"><span data-shf="after-label"></span><span class="shf-dot shf-dot-out"></span></div>
    <div class="shf-hub" data-shf="hub">
      <span class="shf-halo"></span>
      <div class="shf-hub-core">
        <svg width="32" height="32" viewBox="0 0 24 24" aria-hidden="true">
          <rect x="2" y="2" width="20" height="20" fill="#FFFFFF" stroke="#0B0B0D" stroke-width="1.6"/>
          <rect x="7" y="7" width="10" height="10" fill="#2337FF"/>
        </svg>
      </div>
    </div>
    <div class="shf-chip-slot" data-shf="chip-slot"></div>
  </div>
</section>
<div id="soltum-cube-hero"></div>
`;
    content = content.replace('<div id="main"', `${heroFlowHtml}<div id="main"`);
    content = content.replace("</body>", `<script type="module" src="/soltum-hero-flow.js"></script>\n</body>`);

    // Replace only inside HTML text nodes (`>text<`) so attributes/CSS/classes are never touched
    for (const { from, to } of rules) {
      if (!from) continue;
      const rx = new RegExp(`(>[^<]*?)${escapeRegExp(from)}([^<]*?<)`, "g");
      content = content.replace(rx, `$1${to}$2`);
    }
    content = rewriteSoltumNavigation(content);
  } else if (rel !== "contact/index.html") {
    // In Framer .mjs chunks, replace ONLY exact backtick string literals `` `from` ``
    for (const { from, to } of rules) {
      if (!from) continue;
      const exactBacktick = "`" + from + "`";
      const nextBacktick = "`" + to + "`";
      if (content.includes(exactBacktick)) {
        content = content.split(exactBacktick).join(nextBacktick);
      }
    }

    // Update on-page CTA button labels in Framer React chunks to match SSR HTML
    const mjsBtnLabels = [
      ["`Inspect Solscan Risk`", "`Open Dashboard`"],
      ["`See 4-layer stack`", "`See 4-Layer Stack`"],
      ["`Back to Stack`", "`Create Free Vault`"],
      ["`Start 14-day trial`", "`Launch Quantum Vault`"],
      ["`Email SolTum`", "`Contact Team`"],
      ["`Inspect Solscan`", "`Dashboard`"],
    ];
    for (const [oldLbl, newLbl] of mjsBtnLabels) {
      if (content.includes(oldLbl)) {
        content = content.split(oldLbl).join(newLbl);
      }
    }

    // In toplevel-deps, rewrite Header, Footer logo, and dropdown menu Z so React hydration uses real SolTum routes
    if (rel.includes("toplevel-deps.B6ohfYgV.mjs")) {
      content = content
        .replace(
          "function Je({link:e,style:t}){return/*#__PURE__*/ d(`a`,{href:e,",
          "function Je({link:e,style:t}){return/*#__PURE__*/ d(`a`,{href:`/`,"
        )
        .replace(
          "f(M,{href:l,children:/*#__PURE__*/ d(`a`,{className:`tsl-logo`,",
          "f(M,{href:`/`,children:/*#__PURE__*/ d(`a`,{className:`tsl-logo`,"
        )
        .replace(
          "f(M,{href:i,children:/*#__PURE__*/ f(`a`,{className:`tsl-nav_signin`,children:n})})",
          "f(M,{href:`/explore`,children:/*#__PURE__*/ f(`a`,{className:`tsl-nav_signin`,children:`Explorer`})})"
        )
        .replace(
          "f(M,{href:o,children:/*#__PURE__*/ d(`a`,{className:`tsl-btn`,children:[a,Ne()]})})",
          "f(M,{href:`/dashboard`,children:/*#__PURE__*/ d(`a`,{className:`tsl-btn`,children:[`Dashboard`,Ne()]})})"
        )
        .replace(
          "f(M,{href:o,children:/*#__PURE__*/ f(`a`,{className:`tsl-btn`,onClick:P,children:a})})",
          "f(M,{href:`/dashboard`,children:/*#__PURE__*/ f(`a`,{className:`tsl-btn`,onClick:P,children:`Dashboard`})})"
        )
        .replace(
          /Z=\[\{key:`product`[\s\S]*?mobileExtra:\[\{href:`\/overview`,title:`Overview`,text:``,icon:`grid`\}\]\}\]/,
          "Z=[{key:`product`,label:`Product`,cols:[{label:`Product`,items:[{href:`/dashboard`,title:`Vault Dashboard`,text:`Post-quantum wallet, sub-cards, and panic lockdown.`,icon:`layers`},{href:`/explore`,title:`SolTum Explorer`,text:`Inspect shielded PDAs, WOTS+ transfers, and stealth tx.`,icon:`plug`},{href:`/product`,title:`4-Layer Stack`,text:`WOTS+ signatures, shielded PDAs, and zero-gas notes.`,icon:`grid`},{href:`/pricing`,title:`Plans & Limits`,text:`Vault tiers, fuel tank quotas, and relayer coverage.`,icon:`meter`}]}],feature:{href:`/dashboard`,tag:`SolTum Vault`,title:`Quantum-Safe Solana`,text:`Send SOL, lock sub-wallets, and trigger break-glass defense.`,art:`stack`}},{key:`company`,label:`Protocol`,cols:[{label:`Protocol`,items:[{href:`/integrations`,title:`Integrations`,text:`Solana RPC, Phantom, and Fuel Tank relayer setup.`,icon:`cube`},{href:`/about`,title:`Architecture`,text:`How WOTS+ and shielded PDAs protect Solana state.`,icon:`role`},{href:`/face`,title:`Biometric Face`,text:`Interactive 2D liquid telemetry identity surface.`,icon:`views`},{href:`/contact/`,title:`Contact`,text:`Reach the SolTum engineering and security team.`,icon:`mail`}]}]},{key:`resources`,label:`Resources`,cols:[{label:`Read`,items:[{href:`/blog`,title:`Research & Notes`,text:`Post-quantum cryptography notes and protocol updates.`,icon:`doc`},{href:`/careers`,title:`Security Proofs`,text:`Formal verification, threat models, and key rotation.`,icon:`post`}]},{label:`Resources`,items:[{href:`/explore`,title:`Live Explorer`,text:`Real-time shielded commitments and WOTS+ proofs.`,icon:`swatch`},{href:`/dashboard`,title:`Open Dashboard`,text:`Manage your vault, sub-cards, and panic controls.`,icon:`grid`}]}],feature:{href:`/`,tag:`Homepage`,title:`SolTum Protocol`,text:`Explore the full post-quantum execution flow.`,art:`grid`},mobileExtra:[{href:`/`,title:`Homepage`,text:``,icon:`grid`}]}]"
        );
    }
  }

  // Footer social grid: Mail (help.soltum@gmail.com) + X (https://x.com/SoltumXYZ) + GitHub (https://github.com/SolTumLabs/soltum)
  const origSocArr = "[{id:`j18A7Jm4l`,label:`X`,link:`https://x.com`},{id:`Sd63bFzze`,label:`LinkedIn`,link:`https://www.linkedin.com`},{id:`wfG_09uHj`,label:`GitHub`,link:`https://github.com`},{id:`CY615PRwL`,label:`YouTube`,link:`https://www.youtube.com`}]";
  const nextSocArr = "[{id:`j18A7Jm4l`,label:`Mail`,link:`mailto:help.soltum@gmail.com`},{id:`j18A7Jm4l`,label:`X`,link:`https://x.com/SoltumXYZ`},{id:`CY615PRwL`,label:`GitHub`,link:`https://github.com/SolTumLabs/soltum`}]";
  if (content.includes(origSocArr)) {
    content = content.split(origSocArr).join(nextSocArr);
  }
  const origSocDefault = "[{label:`X`,link:`https://x.com`},{label:`LinkedIn`,link:`https://www.linkedin.com`},{label:`GitHub`,link:`https://github.com`},{label:`YouTube`,link:`https://www.youtube.com`}]";
  const nextSocDefault = "[{label:`Mail`,link:`mailto:help.soltum@gmail.com`},{label:`X`,link:`https://x.com/SoltumXYZ`},{label:`GitHub`,link:`https://github.com/SolTumLabs/soltum`}]";
  if (content.includes(origSocDefault)) {
    content = content.split(origSocDefault).join(nextSocDefault);
  }

  for (const [oldAsset, newAsset] of ASSET_SWAPS) {
    if (content.includes(oldAsset)) {
      content = content.split(oldAsset).join(newAsset);
    }
  }
  content = content
    .replace(/mailto:sales@tessel\.io/g, "mailto:help.soltum@gmail.com")
    .replace(/mailto:support@tessel\.io/g, "mailto:help.soltum@gmail.com")
    .replace(/mailto:press@tessel\.io/g, "#")
    .replace(/(?:sales|support|press|security)@tessel\.io/g, "help.soltum@gmail.com");

  if (rel.includes("T9p5xfchd6pSeekz37_RyVV0d1zOpLewPW3lPRodR0U")) {
    content = content
      .replace(/to:41,/g, "to:512,")
      .replace(/to:14,/g, "to:100,")
      .replace(/to:1900,/g, "to:1090,");
  }

  fs.writeFileSync(fullPath, content, "utf8");
  console.log(`Updated ${rel}`);
}
