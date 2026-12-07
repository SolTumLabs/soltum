/**
 * SolTum /face — Macro 2D Liquid Water Face
 * - Exact macro scale, veiled low-detail center face, rich detailed outer skull/ears/neck/stone backdrop, and exact emerald/teal/mint-cream palette
 * - Face stays strictly fixed in position
 * - 2D Shallow-Water Wave PDE: mouse cursor parts liquid away smoothly like touching calm water; scrolling ripples water waves across the face
 * - Zero cards, zero text
 */

(function initLiquidFace() {
  const canvas = document.getElementById("liquid-face");
  if (!canvas) return;

  const gl = canvas.getContext("webgl", {
    alpha: false,
    antialias: true,
    powerPreference: "high-performance",
  });
  if (!gl) return;

  const VERT = `
    attribute vec2 aPos;
    varying vec2 vUv;
    void main() {
      vUv = vec2(aPos.x * 0.5 + 0.5, 0.5 - aPos.y * 0.5);
      gl_Position = vec4(aPos, 0.0, 1.0);
    }
  `;

  const FRAG = `
    precision highp float;

    varying vec2 vUv;

    uniform sampler2D uFaceTex;
    uniform sampler2D uWaveTex;
    uniform vec2 uRes;
    uniform vec2 uTexRes;
    uniform vec2 uPointer;
    uniform float uPtrActive;
    uniform float uScroll;
    uniform float uScrollVel;
    uniform float uTime;

    // Full-screen cover mapping so the macro face matches the exact viewport proportions without side bars
    vec2 screenToFaceUv(vec2 uv) {
      float screenAspect = uRes.x / max(1.0, uRes.y);
      float imgAspect = uTexRes.x / max(1.0, uTexRes.y);
      vec2 p = uv - 0.5;
      if (screenAspect > imgAspect) {
        p.y *= imgAspect / screenAspect;
      } else {
        p.x *= screenAspect / imgAspect;
      }
      // Subtle +4% scale bleed so liquid edge refraction never reveals seam borders
      p /= 1.04;
      return clamp(p + 0.5, vec2(0.002), vec2(0.998));
    }

    void main() {
      // 1. Read 2D shallow-water heightfield & filtered wave gradient
      float h = texture2D(uWaveTex, vUv).r - 0.5;
      vec2 wStep = vec2(1.0 / 192.0, 1.0 / 128.0) * 1.5;
      float hx1 = texture2D(uWaveTex, vUv + vec2(wStep.x, 0.0)).r;
      float hx0 = texture2D(uWaveTex, vUv - vec2(wStep.x, 0.0)).r;
      float hy1 = texture2D(uWaveTex, vUv + vec2(0.0, wStep.y)).r;
      float hy0 = texture2D(uWaveTex, vUv - vec2(0.0, wStep.y)).r;
      vec2 wGrad = vec2(hx1 - hx0, hy1 - hy0) * 1.5;

      // 2. Smooth Jacobian-safe cursor liquid parting ("liquid go away from arrow like water", ZERO pinch)
      float screenAspect = uRes.x / max(1.0, uRes.y);
      vec2 toPixel = vUv - uPointer;
      vec2 toPixelAspect = vec2(toPixel.x * screenAspect, toPixel.y);
      float ptrDist = length(toPixelAspect);
      vec2 ptrDir = toPixelAspect / max(ptrDist, 0.002);

      float partField = exp(-ptrDist * ptrDist * 24.0) * 0.024 * uPtrActive;
      vec2 ptrDisplace = vec2(ptrDir.x / screenAspect, ptrDir.y) * partField;

      // 3. Calm breathing water drift + smooth scroll fluid tide wave (face itself stays fixed)
      float scrollWave = sin(vUv.y * 18.0 - uTime * 3.0 - uScroll * 16.0) * clamp(abs(uScrollVel) * 0.020, 0.0, 0.024);
      vec2 ambientRipple = vec2(
        sin(vUv.y * 11.0 + uTime * 0.95) * 0.0009,
        cos(vUv.x * 10.0 - uTime * 0.80) * 0.0009 + scrollWave
      );

      vec2 fuv = screenToFaceUv(vUv - wGrad * 0.044 - ptrDisplace - ambientRipple);
      vec3 faceCol = texture2D(uFaceTex, fuv).rgb;

      // 4. Subtle bioluminescent water glint ONLY along active wave crests (cursor parting & scroll waves)
      float waveEnergy = clamp(length(wGrad) * 3.2 + abs(h) * 2.8 + exp(-ptrDist * ptrDist * 32.0) * uPtrActive * 0.35 + abs(uScrollVel) * 0.18, 0.0, 1.0);
      vec2 waveN = normalize(wGrad + vec2(0.0001));
      float waterGlint = pow(max(0.0, dot(waveN, normalize(vec2(-0.55, 0.72)))), 3.0) * waveEnergy;

      vec3 mintGlint = vec3(0.84, 0.98, 0.86);
      vec3 outCol = mix(faceCol, mintGlint, clamp(waterGlint * 0.36, 0.0, 0.42));

      gl_FragColor = vec4(clamp(outCol, 0.0, 1.0), 1.0);
    }
  `;

  function compileShader(type, src) {
    const sh = gl.createShader(type);
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      console.error(gl.getShaderInfoLog(sh));
      gl.deleteShader(sh);
      return null;
    }
    return sh;
  }

  const vs = compileShader(gl.VERTEX_SHADER, VERT);
  const fs = compileShader(gl.FRAGMENT_SHADER, FRAG);
  if (!vs || !fs) return;

  const prog = gl.createProgram();
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    console.error(gl.getProgramInfoLog(prog));
    return;
  }
  gl.useProgram(prog);

  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);

  const aPos = gl.getAttribLocation(prog, "aPos");
  gl.enableVertexAttribArray(aPos);
  gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);

  const uFaceTex = gl.getUniformLocation(prog, "uFaceTex");
  const uWaveTex = gl.getUniformLocation(prog, "uWaveTex");
  const uRes = gl.getUniformLocation(prog, "uRes");
  const uTexRes = gl.getUniformLocation(prog, "uTexRes");
  const uPointer = gl.getUniformLocation(prog, "uPointer");
  const uPtrActive = gl.getUniformLocation(prog, "uPtrActive");
  const uScroll = gl.getUniformLocation(prog, "uScroll");
  const uScrollVel = gl.getUniformLocation(prog, "uScrollVel");
  const uTime = gl.getUniformLocation(prog, "uTime");

  // 2D Shallow-Water Wave Grid
  const WW = 192;
  const WH = 128;
  let wPrev = new Float32Array(WW * WH);
  let wCurr = new Float32Array(WW * WH);
  let wNext = new Float32Array(WW * WH);
  const waveBytes = new Uint8Array(WW * WH * 4);

  function disturbWater(uNorm, vNorm, strength, radiusPx) {
    const cx = Math.round(uNorm * (WW - 1));
    const cy = Math.round(vNorm * (WH - 1));
    const r = radiusPx;
    const r2 = r * r;
    for (let dy = -r; dy <= r; dy++) {
      const y = cy + dy;
      if (y <= 1 || y >= WH - 2) continue;
      for (let dx = -r; dx <= r; dx++) {
        const x = cx + dx;
        if (x <= 1 || x >= WW - 2) continue;
        const d2 = dx * dx + dy * dy;
        if (d2 <= r2) {
          const w = Math.exp(-d2 / (r2 * 0.44));
          wCurr[y * WW + x] += strength * w;
        }
      }
    }
  }

  function stepWater() {
    const damping = 0.964;
    for (let y = 1; y < WH - 1; y++) {
      const row = y * WW;
      for (let x = 1; x < WW - 1; x++) {
        const idx = row + x;
        const avg = (wCurr[idx - 1] + wCurr[idx + 1] + wCurr[idx - WW] + wCurr[idx + WW]) * 0.5;
        let v = (avg - wPrev[idx]) * damping;
        if (v > 1.0) v = 1.0;
        if (v < -1.0) v = -1.0;
        wNext[idx] = v;
      }
    }
    const tmp = wPrev;
    wPrev = wCurr;
    wCurr = wNext;
    wNext = tmp;

    for (let i = 0; i < WW * WH; i++) {
      const b = Math.max(0, Math.min(255, Math.round((wCurr[i] * 0.5 + 0.5) * 255)));
      const o = i * 4;
      waveBytes[o] = b;
      waveBytes[o + 1] = 128;
      waveBytes[o + 2] = 128;
      waveBytes[o + 3] = 255;
    }
  }

  const faceTex = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, faceTex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([6, 10, 9, 255]));

  let texWidth = 1408;
  let texHeight = 768;
  const img = new Image();
  img.onload = () => {
    texWidth = img.naturalWidth || 1408;
    texHeight = img.naturalHeight || 768;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, faceTex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
  };
  img.src = "/assets/soltum-face.jpg";

  const waveTex = gl.createTexture();
  gl.activeTexture(gl.TEXTURE1);
  gl.bindTexture(gl.TEXTURE_2D, waveTex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);

  gl.uniform1i(uFaceTex, 0);
  gl.uniform1i(uWaveTex, 1);

  let targetScroll = 0.0;
  let currentScroll = 0.0;
  let scrollVel = 0;

  let ptrU = 0.5;
  let ptrV = 0.5;
  let lastPtrU = 0.5;
  let lastPtrV = 0.5;
  let ptrActive = 0.0;

  function readScrollFraction() {
    const maxScroll = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    return Math.min(1, Math.max(0, window.scrollY / maxScroll));
  }

  window.addEventListener("scroll", () => {
    targetScroll = readScrollFraction();
  }, { passive: true });

  window.addEventListener("wheel", (e) => {
    scrollVel += Math.max(-2.2, Math.min(2.2, e.deltaY * 0.008));
    disturbWater(ptrU, ptrV, Math.sign(e.deltaY) * -0.10, 8);
  }, { passive: true });

  window.addEventListener("pointermove", (e) => {
    ptrU = e.clientX / Math.max(1, window.innerWidth);
    ptrV = e.clientY / Math.max(1, window.innerHeight);
    const speed = Math.hypot(ptrU - lastPtrU, ptrV - lastPtrV);
    lastPtrU = ptrU;
    lastPtrV = ptrV;
    ptrActive = 1.0;
    if (speed > 0.002) {
      disturbWater(ptrU, ptrV, -Math.min(0.24, 0.06 + speed * 2.2), 8);
    }
  }, { passive: true });

  window.addEventListener("pointerdown", (e) => {
    ptrU = e.clientX / Math.max(1, window.innerWidth);
    ptrV = e.clientY / Math.max(1, window.innerHeight);
    ptrActive = 1.0;
    disturbWater(ptrU, ptrV, -0.32, 10);
  }, { passive: true });

  function resize() {
    const dpr = Math.min(2.0, window.devicePixelRatio || 1);
    const w = Math.round(window.innerWidth * dpr);
    const h = Math.round(window.innerHeight * dpr);
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
      gl.viewport(0, 0, w, h);
    }
  }
  window.addEventListener("resize", resize);
  resize();

  const t0 = performance.now() * 0.001;

  function frame(nowMs) {
    const t = nowMs * 0.001 - t0;

    const prev = currentScroll;
    currentScroll += (targetScroll - currentScroll) * 0.09;
    const delta = (currentScroll - prev) * 40.0;
    scrollVel = scrollVel * 0.90 + delta * 0.35;
    ptrActive *= 0.94;

    stepWater();
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, waveTex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, WW, WH, 0, gl.RGBA, gl.UNSIGNED_BYTE, waveBytes);

    gl.uniform2f(uRes, canvas.width, canvas.height);
    gl.uniform2f(uTexRes, texWidth, texHeight);
    gl.uniform2f(uPointer, ptrU, ptrV);
    gl.uniform1f(uPtrActive, ptrActive);
    gl.uniform1f(uScroll, currentScroll);
    gl.uniform1f(uScrollVel, scrollVel);
    gl.uniform1f(uTime, t);

    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    requestAnimationFrame(frame);
  }

  requestAnimationFrame(frame);
})();
