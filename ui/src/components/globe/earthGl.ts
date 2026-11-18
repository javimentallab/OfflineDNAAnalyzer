// The picture of the Earth on the live globe, drawn by the graphics card in one pass: a square
// covering the globe whose every pixel works out which longitude and latitude it shows (the
// inverse of d3's orthographic projection with the same rotation) and takes that colour from the
// equirectangular image (NASA Blue Marble, public domain, inside the program). Nothing is cut
// into tiles and nothing is fetched, so turning and zooming cost one draw call per frame.
//
// The image is loaded once per window; a 4096-pixel copy goes to the card first (quick to send)
// and the full 8192-pixel one only when the globe is zoomed in enough to need it.
import earthUrl from "@/assets/globe/earth.jpg?url";

let images: Promise<{ full: HTMLImageElement; small: HTMLCanvasElement }> | null = null;

function loadEarth() {
  images ??= (async () => {
    const full = new Image();
    full.decoding = "async";
    full.src = earthUrl;
    await full.decode();
    const small = document.createElement("canvas");
    small.width = Math.min(4096, full.naturalWidth);
    small.height = Math.round((small.width * full.naturalHeight) / full.naturalWidth);
    const g = small.getContext("2d");
    if (!g) throw new Error("no 2d context");
    g.imageSmoothingQuality = "high";
    g.drawImage(full, 0, 0, small.width, small.height);
    return { full, small };
  })();
  return images;
}

const VERTEX = `#version 300 es
in vec2 a_pos;
void main() { gl_Position = vec4(a_pos, 0.0, 1.0); }`;

const FRAGMENT = `#version 300 es
precision highp float;
uniform sampler2D u_tex;
uniform vec2 u_centre;   // centre of the globe in device pixels, from the bottom left
uniform float u_radius;  // radius of the globe in device pixels
uniform vec2 u_view;     // longitude and latitude at the centre of the view, in radians
uniform float u_bright;
out vec4 colour;
const float PI = 3.141592653589793;
void main() {
  vec2 s = (gl_FragCoord.xy - u_centre) / u_radius;
  float r2 = dot(s, s);
  float px = 1.0 / u_radius;
  float alpha = 1.0 - smoothstep(1.0 - px, 1.0 + px, sqrt(r2));
  if (alpha <= 0.0) discard;
  // Point of the sphere seen here, turned back by d3's rotation [-lon0, -lat0].
  float X = sqrt(max(0.0, 1.0 - r2));
  float c = cos(u_view.y), k = sin(u_view.y);
  float x = X * c - s.y * k;
  float z = s.y * c + X * k;
  float lon = atan(s.x, x) + u_view.x;
  float lat = asin(clamp(z, -1.0, 1.0));
  vec2 uv = vec2(fract(lon / (2.0 * PI) + 0.5), 0.5 - lat / PI);
  // Where the image wraps round (longitude 180) the jump in uv would pick the smallest copy of
  // the image and draw a seam: take the slopes from a copy of uv that does not jump there.
  vec2 uv2 = vec2(fract(uv.x + 0.5), uv.y);
  vec2 dx = dFdx(uv), dy = dFdy(uv), dx2 = dFdx(uv2), dy2 = dFdy(uv2);
  if (dot(dx2, dx2) + dot(dy2, dy2) < dot(dx, dx) + dot(dy, dy)) { dx = dx2; dy = dy2; }
  vec3 rgb = textureGrad(u_tex, uv, dx, dy).rgb;
  // Soft light from the upper left and a slightly darker rim, so that it looks round.
  vec3 n = vec3(s, X);
  float light = 0.80 + 0.28 * max(dot(n, normalize(vec3(-0.45, 0.55, 0.70))), 0.0);
  float rim = 0.82 + 0.18 * sqrt(X);
  rgb *= light * rim * u_bright;
  colour = vec4(rgb * alpha, alpha);
}`;

export interface EarthView {
  /** Centre of the globe in CSS pixels from the top left of the canvas. */
  cx: number;
  cy: number;
  /** Radius of the globe in CSS pixels. */
  radius: number;
  /** Longitude and latitude at the centre of the view, in degrees. */
  lon: number;
  lat: number;
  bright: number;
}

export interface EarthGl {
  /** Draws the Earth; false while the image is not on the card yet. */
  draw(v: EarthView, width: number, height: number, dpr: number): boolean;
  dispose(): void;
}

/// The renderer for one canvas, or null when the window has no WebGL 2 (the globe then draws a
/// plain map instead). `onReady` is called when the picture can be drawn, and again when the
/// sharper copy arrives.
export function createEarthGl(canvas: HTMLCanvasElement, onReady: () => void): EarthGl | null {
  const gl = canvas.getContext("webgl2", { alpha: true, premultipliedAlpha: true, antialias: false, preserveDrawingBuffer: true });
  if (!gl) return null;
  const shader = (type: number, src: string) => {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader");
    return s;
  };
  const program = gl.createProgram()!;
  try {
    gl.attachShader(program, shader(gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, shader(gl.FRAGMENT_SHADER, FRAGMENT));
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "link");
  } catch (e) {
    console.warn("globe: WebGL 2 shader failed, using the plain map", e);
    return null;
  }
  const quad = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, quad);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  const aPos = gl.getAttribLocation(program, "a_pos");
  const u = {
    centre: gl.getUniformLocation(program, "u_centre"),
    radius: gl.getUniformLocation(program, "u_radius"),
    view: gl.getUniformLocation(program, "u_view"),
    bright: gl.getUniformLocation(program, "u_bright"),
    tex: gl.getUniformLocation(program, "u_tex"),
  };
  const aniso = gl.getExtension("EXT_texture_filter_anisotropic");
  const texture = gl.createTexture();
  let level: "none" | "small" | "full" = "none";
  let wantFull = false;
  let disposed = false;
  let lost = false;

  const upload = (src: TexImageSource, which: "small" | "full") => {
    if (disposed || lost) return;
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB8, gl.RGB, gl.UNSIGNED_BYTE, src);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));
    level = which;
    onReady();
  };
  const fetchFull = () => {
    if (level === "full" || wantFull) return;
    wantFull = true;
    void loadEarth().then(({ full }) => {
      if (full.naturalWidth <= gl.getParameter(gl.MAX_TEXTURE_SIZE)) upload(full, "full");
    });
  };
  void loadEarth()
    .then(({ small }) => {
      if (level === "none") upload(small, "small");
    })
    .catch((e) => console.warn("globe: the Earth image did not load", e));
  canvas.addEventListener("webglcontextlost", (e) => {
    e.preventDefault();
    lost = true;
    level = "none";
  });

  return {
    draw(v, width, height, dpr) {
      if (lost || level === "none") return false;
      const w = Math.max(1, Math.round(width * dpr));
      const h = Math.max(1, Math.round(height * dpr));
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      // A 4096-pixel image covers a globe of about 650 pixels of radius sharply.
      if (v.radius * dpr > 600) fetchFull();
      gl.viewport(0, 0, w, h);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.useProgram(program);
      gl.bindBuffer(gl.ARRAY_BUFFER, quad);
      gl.enableVertexAttribArray(aPos);
      gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.uniform1i(u.tex, 0);
      gl.uniform2f(u.centre, v.cx * dpr, h - v.cy * dpr);
      gl.uniform1f(u.radius, v.radius * dpr);
      gl.uniform2f(u.view, (v.lon * Math.PI) / 180, (v.lat * Math.PI) / 180);
      gl.uniform1f(u.bright, v.bright);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      return true;
    },
    dispose() {
      disposed = true;
      gl.deleteTexture(texture);
      gl.deleteBuffer(quad);
      gl.deleteProgram(program);
      // Not loseContext(): React may mount the globe again on the same canvas, and a lost
      // context cannot draw any more.
    },
  };
}
