import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const outDir = path.join("src-tauri", "icons");
fs.mkdirSync(outDir, { recursive: true });

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const b = Buffer.alloc(12 + data.length);
  b.writeUInt32BE(data.length, 0);
  b.write(type, 4, 4, "ascii");
  data.copy(b, 8);
  b.writeUInt32BE(crc32(b.subarray(4, 8 + data.length)), 8 + data.length);
  return b;
}

function encodePng(size, rgba) {
  const raw = Buffer.alloc((size * 4 + 1) * size);
  for (let y = 0; y < size; y++) {
    const rowStart = y * (size * 4 + 1);
    raw[rowStart] = 0;
    rgba.copy(raw, rowStart + 1, y * size * 4, (y + 1) * size * 4);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", zlib.deflateSync(raw, { level: 9 })),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

function distToSeg(px, py, ax, ay, bx, by) {
  const vx = bx - ax;
  const vy = by - ay;
  const wx = px - ax;
  const wy = py - ay;
  const c1 = vx * wx + vy * wy;
  if (c1 <= 0) return Math.hypot(px - ax, py - ay);
  const c2 = vx * vx + vy * vy;
  if (c2 <= c1) return Math.hypot(px - bx, py - by);
  const t = c1 / c2;
  return Math.hypot(px - (ax + t * vx), py - (ay + t * vy));
}

function sdRoundedBox(px, py, bx, by, r) {
  const qx = Math.abs(px) - bx + r;
  const qy = Math.abs(py) - by + r;
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r;
}

const PULSE_PTS = [
  [0.18, 0.54],
  [0.33, 0.54],
  [0.42, 0.28],
  [0.53, 0.74],
  [0.63, 0.43],
  [0.70, 0.54],
  [0.82, 0.54],
];

function sampleBrand(u, v) {
  const sd = sdRoundedBox(u - 0.5, v - 0.5, 0.45, 0.45, 0.12);
  if (sd > 0.012) return [0, 0, 0, 0];

  const boxAlpha = Math.min(1, Math.max(0, (0.008 - sd) / 0.016));
  const grad = Math.min(1, Math.max(0, u * 0.45 + v * 0.75));
  let r = 11 + grad * 16;
  let g = 18 + grad * 24;
  let b = 36 + grad * 48;

  // Subtle inner rim highlight
  if (sd > -0.025) {
    const rim = Math.min(1, Math.max(0, 1 - Math.abs(sd + 0.012) / 0.014));
    r += rim * 48;
    g += rim * 88;
    b += rim * 130;
  }

  // Pulse wave distance
  let minD = 99;
  for (let i = 0; i < PULSE_PTS.length - 1; i++) {
    const [ax, ay] = PULSE_PTS[i];
    const [bx, by] = PULSE_PTS[i + 1];
    minD = Math.min(minD, distToSeg(u, v, ax, ay, bx, by));
  }

  // Soft cyan glow
  const glow = Math.exp(-(minD * minD) / 0.0045) * 0.52;
  r += glow * 35;
  g += glow * 185;
  b += glow * 245;

  // Crisp pulse stroke
  const strokeHalf = 0.036;
  if (minD < strokeHalf + 0.01) {
    const k = Math.min(1, Math.max(0, (strokeHalf + 0.006 - minD) / 0.012));
    const sr = 56 + u * 85;
    const sg = 215 - u * 25;
    const sb = 255;
    r = r * (1 - k) + sr * k;
    g = g * (1 - k) + sg * k;
    b = b * (1 - k) + sb * k;
  }

  // Amber live notification beacon (top-right)
  const bd = Math.hypot(u - 0.78, v - 0.24);
  const bGlow = Math.exp(-(bd * bd) / 0.004) * 0.45;
  r += bGlow * 245;
  g += bGlow * 158;
  b += bGlow * 11;
  if (bd < 0.072) {
    const k = Math.min(1, Math.max(0, (0.068 - bd) / 0.012));
    r = r * (1 - k) + 251 * k;
    g = g * (1 - k) + 191 * k;
    b = b * (1 - k) + 36 * k;
  }

  return [
    Math.min(255, Math.round(r)),
    Math.min(255, Math.round(g)),
    Math.min(255, Math.round(b)),
    Math.round(boxAlpha * 255),
  ];
}

function renderIcon(size) {
  const ss = size <= 48 ? 4 : 2;
  const rgba = Buffer.alloc(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < ss; sy++) {
        for (let sx = 0; sx < ss; sx++) {
          const u = (x + (sx + 0.5) / ss) / size;
          const v = (y + (sy + 0.5) / ss) / size;
          const [cr, cg, cb, ca] = sampleBrand(u, v);
          r += cr * ca;
          g += cg * ca;
          b += cb * ca;
          a += ca;
        }
      }
      const n = ss * ss;
      const idx = (y * size + x) * 4;
      if (a > 0) {
        rgba[idx] = Math.round(r / a);
        rgba[idx + 1] = Math.round(g / a);
        rgba[idx + 2] = Math.round(b / a);
        rgba[idx + 3] = Math.round(a / n);
      }
    }
  }
  return encodePng(size, rgba);
}

function buildMultiIco(entries) {
  const header = Buffer.alloc(6 + entries.length * 16);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(entries.length, 4);
  let offset = header.length;
  entries.forEach(({ size, png }, i) => {
    const pos = 6 + i * 16;
    header[pos] = size >= 256 ? 0 : size;
    header[pos + 1] = size >= 256 ? 0 : size;
    header.writeUInt16LE(1, pos + 4);
    header.writeUInt16LE(32, pos + 6);
    header.writeUInt32LE(png.length, pos + 8);
    header.writeUInt32LE(offset, pos + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...entries.map((e) => e.png)]);
}

const p16 = renderIcon(16);
const p32 = renderIcon(32);
const p48 = renderIcon(48);
const p128 = renderIcon(128);
const p256 = renderIcon(256);

fs.writeFileSync(path.join(outDir, "32x32.png"), p32);
fs.writeFileSync(path.join(outDir, "128x128.png"), p128);
fs.writeFileSync(path.join(outDir, "128x128@2x.png"), p256);
fs.writeFileSync(path.join(outDir, "icon.png"), p256);
fs.writeFileSync(
  path.join(outDir, "icon.ico"),
  buildMultiIco([
    { size: 16, png: p16 },
    { size: 32, png: p32 },
    { size: 48, png: p48 },
    { size: 256, png: p256 },
  ])
);
console.log("Generated multi-resolution AI Pulse brand icons successfully.");
