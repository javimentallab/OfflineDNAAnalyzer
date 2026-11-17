// The picture of the Earth on the globe, without any network: one equirectangular image kept
// inside the program (NASA Blue Marble, public domain) cut into map tiles on the fly.
//
// MapLibre asks for tiles `earth://z/x/y` in the Web Mercator grid; each one is drawn here row
// by row from the image (latitude -> image row), from a copy of the image of about the right
// size so that it is neither blurred nor full of jagged edges. Nothing is fetched: the image
// is loaded as an <img> (allowed by the window's policy) and the tiles go back to MapLibre as
// encoded bytes.
import earthUrl from "@/assets/globe/earth.jpg?url";

export const EARTH_PROTOCOL = "earth";
export const EARTH_MAX_ZOOM = 5;
const TILE = 256;

let levels: Promise<HTMLCanvasElement[]> | null = null;

/// The image and halved copies of it (8192, 4096, 2048 and 1024 pixels wide).
function loadLevels(): Promise<HTMLCanvasElement[]> {
  levels ??= (async () => {
    const img = new Image();
    img.decoding = "async";
    img.src = earthUrl;
    await img.decode();
    const out: HTMLCanvasElement[] = [];
    let src: CanvasImageSource = img;
    let w = img.naturalWidth;
    let h = img.naturalHeight;
    for (let i = 0; i < 4; i++) {
      const c = document.createElement("canvas");
      c.width = w;
      c.height = h;
      const g = c.getContext("2d");
      if (!g) break;
      g.imageSmoothingQuality = "high";
      g.drawImage(src, 0, 0, w, h);
      out.push(c);
      src = c;
      w = Math.round(w / 2);
      h = Math.round(h / 2);
    }
    return out;
  })();
  return levels;
}

/// The smallest copy with at least one image pixel per tile pixel at zoom `z`.
function pick(all: HTMLCanvasElement[], z: number): HTMLCanvasElement {
  const need = TILE * 2 ** z;
  let best = all[0];
  for (const c of all) if (c.width >= need) best = c;
  return best;
}

async function tile(z: number, x: number, y: number): Promise<ArrayBuffer> {
  const src = pick(await loadLevels(), z);
  const n = 2 ** z;
  const c = document.createElement("canvas");
  c.width = TILE;
  c.height = TILE;
  const g = c.getContext("2d");
  if (!g) throw new Error("no canvas");
  g.imageSmoothingQuality = "high";
  const W = src.width;
  const H = src.height;
  const sx = (x / n) * W;
  const sw = W / n;
  for (let py = 0; py < TILE; py++) {
    // Latitude at the middle of this row of the tile, and the matching row of the image.
    const yn = (y + (py + 0.5) / TILE) / n;
    const lat = (Math.atan(Math.sinh(Math.PI * (1 - 2 * yn))) * 180) / Math.PI;
    const sy = Math.min(H - 1, Math.max(0, ((90 - lat) / 180) * H));
    g.drawImage(src, sx, Math.floor(sy), sw, 1, 0, py, TILE, 1);
  }
  const blob = await new Promise<Blob | null>((r) => c.toBlob(r, "image/jpeg", 0.9));
  if (!blob) throw new Error("no tile");
  return blob.arrayBuffer();
}

/// MapLibre protocol handler for `earth://z/x/y`.
export async function earthProtocol(params: { url: string }): Promise<{ data: ArrayBuffer }> {
  const m = /(\d+)\/(\d+)\/(\d+)/.exec(params.url);
  if (!m) throw new Error(`bad tile ${params.url}`);
  return { data: await tile(+m[1], +m[2], +m[3]) };
}
