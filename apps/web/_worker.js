const SLASH_REDIRECTS = new Set([
  "/pricing/",
  "/product/",
  "/integrations/",
  "/about/",
  "/careers/",
  "/blog/",
  "/explore/",
  "/dashboard/",
  "/face/",
  "/cards/",
  "/wallet/",
  "/docs/",
]);

const SPA_PREFIXES = ["/pricing", "/product", "/integrations", "/about", "/careers", "/blog"];

async function serveAssetHtml(env, requestUrl, filePath) {
  return env.ASSETS.fetch(new Request(new URL(filePath, requestUrl.origin).toString()));
}

async function serveRouteShell(env, requestUrl) {
  const res = await serveAssetHtml(env, requestUrl, "/index.html");
  let html = await res.text();
  html = html.replace("<head>", '<head><base href="/">');
  const mainIdx = html.indexOf('<div id="main"');
  const bodyEnd = html.indexOf('<script type="module"', mainIdx);
  if (mainIdx !== -1 && bodyEnd !== -1) {
    html = html.slice(0, mainIdx) + '<div id="main"></div><div id="__framer-badge-container" style="display:none"></div>\n' + html.slice(bodyEnd);
  }
  return new Response(html, {
    status: res.status,
    headers: { "Content-Type": "text/html; charset=utf-8" },
  });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const p = url.pathname;

    if (
      p.startsWith("/api/") ||
      p === "/ws/live" ||
      (request.method === "POST" && p === "/")
    ) {
      return env.SOLTUM_BACKEND.fetch(request);
    }

    if (p === "/scan" || p === "/scan/") {
      return Response.redirect(new URL("/explore", url.origin).toString(), 302);
    }
    if (p === "/overview" || p === "/overview/") {
      return Response.redirect(new URL("/", url.origin).toString(), 302);
    }
    if (SLASH_REDIRECTS.has(p)) {
      return Response.redirect(new URL(p.slice(0, -1), url.origin).toString(), 302);
    }
    if (
      (p.startsWith("/integrations/") || p.startsWith("/careers/") || p.startsWith("/blog/")) &&
      p.endsWith("/")
    ) {
      return Response.redirect(new URL(p.slice(0, -1), url.origin).toString(), 302);
    }

    if (p === "/cards") return serveAssetHtml(env, url, "/cards.html");
    if (p === "/wallet") return serveAssetHtml(env, url, "/wallet.html");
    if (p === "/docs") return serveAssetHtml(env, url, "/docs/index.html");
    if (p === "/explore") return serveAssetHtml(env, url, "/explore.html");
    if (p === "/dashboard") return serveAssetHtml(env, url, "/dashboard.html");
    if (p === "/face") return serveAssetHtml(env, url, "/face.html");
    if (p.startsWith("/scan/")) return serveAssetHtml(env, url, "/scan.html");

    if (SPA_PREFIXES.some((prefix) => p === prefix || p.startsWith(`${prefix}/`))) {
      return serveRouteShell(env, url);
    }

    if (p.startsWith("/assets/framer.com/edit")) {
      return new Response("export function createEditorBar(){return ()=>null;} export default {createEditorBar};", {
        status: 200,
        headers: { "Content-Type": "application/javascript; charset=utf-8" },
      });
    }
    if (p.startsWith("/assets/fonts.googleapis.com/")) {
      const assetRes = await env.ASSETS.fetch(request);
      const h = new Headers(assetRes.headers);
      h.set("Content-Type", "text/css; charset=utf-8");
      return new Response(assetRes.body, { status: assetRes.status, headers: h });
    }

    return env.ASSETS.fetch(request);
  },
};
