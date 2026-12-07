/**
 * Crosshair Lab – the single renderer. Designer canvas, thumbnails, SVG/PNG export and the
 * desktop overlay all draw with `renderSvg`, so the overlay looks exactly like the preview.
 */
import { HALF, type Design, type Layer, type ShapeLayer } from "./model";

const esc = (s: string) => s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
const n = (v: number) => (Math.round(v * 100) / 100).toString();

interface Geo { d: string; stroked: boolean }

function ellipse(rx: number, ry: number) {
  return `M ${n(-rx)} 0 A ${n(rx)} ${n(ry)} 0 1 0 ${n(rx)} 0 A ${n(rx)} ${n(ry)} 0 1 0 ${n(-rx)} 0 Z`;
}
function poly(pts: Array<[number, number]>, close = true) {
  return pts.map(([x, y], i) => `${i ? "L" : "M"} ${n(x)} ${n(y)}`).join(" ") + (close ? " Z" : "");
}
const polar = (r: number, deg: number): [number, number] => [r * Math.cos((deg * Math.PI) / 180), r * Math.sin((deg * Math.PI) / 180)];

function shapeGeo(s: ShapeLayer): Geo {
  const w = s.w / 2;
  const h = s.h / 2;
  const filled = (d: string): Geo => ({ d, stroked: !s.fill });
  switch (s.kind) {
    case "circle": return filled(ellipse(w, h));
    case "square": return filled(poly([[-w, -w], [w, -w], [w, w], [-w, w]]));
    case "rectangle": return filled(poly([[-w, -h], [w, -h], [w, h], [-w, h]]));
    case "triangle": return filled(poly([[0, -h], [w, h], [-w, h]]));
    case "diamond": return filled(poly([[0, -h], [w, 0], [0, h], [-w, 0]]));
    case "halfcircle": return filled(`M ${n(-w)} 0 A ${n(w)} ${n(w)} 0 0 1 ${n(w)} 0${s.fill ? " Z" : ""}`);
    case "star": {
      const pts: Array<[number, number]> = [];
      for (let i = 0; i < 10; i++) pts.push(polar(i % 2 ? w * 0.4 : w, -90 + i * 36));
      return filled(poly(pts));
    }
    case "polygon": return filled(poly(s.points));
    case "arc": {
      if (s.sweep >= 360) return { d: ellipse(w, w), stroked: true };
      const [x1, y1] = polar(w, -90 - s.sweep / 2);
      const [x2, y2] = polar(w, -90 + s.sweep / 2);
      return { d: `M ${n(x1)} ${n(y1)} A ${n(w)} ${n(w)} 0 ${s.sweep > 180 ? 1 : 0} 1 ${n(x2)} ${n(y2)}`, stroked: true };
    }
    case "chevron-in": return { d: poly([[-w, -h], [0, h], [w, -h]], false), stroked: true };
    case "chevron-out": return { d: poly([[-w, h], [0, -h], [w, h]], false), stroked: true };
    case "t": return { d: `M ${n(-w)} ${n(-h)} H ${n(w)} M 0 ${n(-h)} V ${n(h)}`, stroked: true };
    case "cross": return { d: `M ${n(-w)} 0 H ${n(w)} M 0 ${n(-h)} V ${n(h)}`, stroked: true };
    case "radial": {
      let d = "";
      for (let i = 0; i < s.arms; i++) {
        const a = -90 + (i * 360) / s.arms;
        const [x1, y1] = polar(s.inner, a);
        const [x2, y2] = polar(Math.max(s.inner, w), a);
        d += `M ${n(x1)} ${n(y1)} L ${n(x2)} ${n(y2)} `;
      }
      return { d: d.trim(), stroked: true };
    }
  }
}

/** Unrotated box of a layer in its own coordinates (used for selection handles). */
export function localBox(l: Layer): { x: number; y: number; w: number; h: number } {
  switch (l.type) {
    case "line": {
      const { length: len, thickness: t, gap } = l;
      if (l.dir === "top") return { x: -t / 2, y: -(gap + len), w: t, h: len };
      if (l.dir === "bottom") return { x: -t / 2, y: gap, w: t, h: len };
      if (l.dir === "left") return { x: -(gap + len), y: -t / 2, w: len, h: t };
      return { x: gap, y: -t / 2, w: len, h: t };
    }
    case "dot": return { x: -l.size / 2, y: -l.size / 2, w: l.size, h: l.size };
    case "text": {
      const w = Math.max(1, [...l.text].length) * l.size * 0.62;
      return { x: -w / 2, y: -l.size / 2, w, h: l.size };
    }
    case "image": return { x: -l.w / 2, y: -l.h / 2, w: l.w, h: l.h };
    case "shape": {
      if (l.kind === "polygon") {
        const xs = l.points.map((p) => p[0]);
        const ys = l.points.map((p) => p[1]);
        return { x: Math.min(...xs), y: Math.min(...ys), w: Math.max(...xs) - Math.min(...xs), h: Math.max(...ys) - Math.min(...ys) };
      }
      const h = l.kind === "square" || l.kind === "star" || l.kind === "radial" || l.kind === "arc" ? l.w : l.kind === "halfcircle" ? l.w / 2 : l.h;
      return { x: -l.w / 2, y: l.kind === "halfcircle" ? -l.w / 2 : -h / 2, w: l.w, h };
    }
  }
}

function layerBody(l: Layer, outline: boolean): string {
  const oc = l.outline.color;
  const ow = l.outline.width;
  switch (l.type) {
    case "line": {
      const b = localBox(l);
      const r = `x="${n(b.x)}" y="${n(b.y)}" width="${n(b.w)}" height="${n(b.h)}"`;
      return outline ? `<rect ${r} fill="${oc}" stroke="${oc}" stroke-width="${n(ow * 2)}" stroke-linejoin="miter"/>` : `<rect ${r} fill="${l.color}"/>`;
    }
    case "dot": {
      const s = l.size / 2;
      const d = l.shape === "circle" ? ellipse(s, s) : l.shape === "square" ? poly([[-s, -s], [s, -s], [s, s], [-s, s]]) : poly([[0, -s * 1.3], [s * 1.3, 0], [0, s * 1.3], [-s * 1.3, 0]]);
      return outline ? `<path d="${d}" fill="${oc}" stroke="${oc}" stroke-width="${n(ow * 2)}"/>` : `<path d="${d}" fill="${l.color}"/>`;
    }
    case "shape": {
      const g = shapeGeo(l);
      if (g.stroked) {
        const sw = outline ? l.stroke + ow * 2 : l.stroke;
        return `<path d="${g.d}" fill="none" stroke="${outline ? oc : l.color}" stroke-width="${n(sw)}" stroke-linecap="butt" stroke-linejoin="miter"/>`;
      }
      return outline ? `<path d="${g.d}" fill="${oc}" stroke="${oc}" stroke-width="${n(ow * 2)}" stroke-linejoin="miter"/>` : `<path d="${g.d}" fill="${l.color}"/>`;
    }
    case "text": {
      const family = l.font === "mono" ? "Consolas, monospace" : l.font === "serif" ? "Georgia, serif" : "Segoe UI, Arial, sans-serif";
      const attrs = `text-anchor="middle" dominant-baseline="central" font-size="${n(l.size)}" font-weight="${Math.round(l.weight)}" font-family="${family}"`;
      return outline
        ? `<text ${attrs} fill="${oc}" stroke="${oc}" stroke-width="${n(ow * 2)}" stroke-linejoin="round">${esc(l.text)}</text>`
        : `<text ${attrs} fill="${l.color}">${esc(l.text)}</text>`;
    }
    case "image": {
      const box = `x="${n(-l.w / 2)}" y="${n(-l.h / 2)}" width="${n(l.w)}" height="${n(l.h)}"`;
      return outline ? `<rect ${box} fill="none" stroke="${oc}" stroke-width="${n(ow * 2)}"/>` : `<image ${box} href="${l.src}" preserveAspectRatio="none"/>`;
    }
  }
}

export function layerTransform(l: Layer) {
  return `translate(${n(l.x)} ${n(l.y)}) rotate(${n(l.rotation)})`;
}

export interface RenderOptions {
  /** Unique prefix for filter ids when several SVGs are on one page. */
  uid?: string;
  /** Output size in px (width = height). */
  px?: number;
  /** Add data-layer attributes for hit testing in the designer. */
  interactive?: boolean;
}

export function renderSvg(d: Design, o: RenderOptions = {}): string {
  const uid = (o.uid ?? "x").replace(/[^a-z0-9-]/gi, "");
  let defs = "";
  let body = "";
  for (const l of d.layers) {
    if (!l.visible) continue;
    const fid = `${uid}-f-${l.id.replace(/[^a-z0-9]/gi, "")}`;
    const fx = l.blur > 0 || l.glow.on;
    if (fx) {
      let f = `<filter id="${fid}" x="-100%" y="-100%" width="300%" height="300%" color-interpolation-filters="sRGB">`;
      let src = "SourceGraphic";
      if (l.blur > 0) {
        f += `<feGaussianBlur in="SourceGraphic" stdDeviation="${n(l.blur / 2)}" result="b"/>`;
        src = "b";
      }
      if (l.glow.on) f += `<feDropShadow in="${src}" dx="0" dy="0" stdDeviation="${n(l.glow.size)}" flood-color="${l.glow.color}" flood-opacity="1"/>`;
      f += "</filter>";
      defs += f;
    }
    const attrs = `transform="${layerTransform(l)}" opacity="${n(l.opacity)}"${fx ? ` filter="url(#${fid})"` : ""}${o.interactive ? ` data-layer="${esc(l.id)}"` : ""}`;
    body += `<g ${attrs}>${l.outline.on && l.outline.width > 0 ? layerBody(l, true) : ""}${layerBody(l, false)}</g>`;
  }
  const size = o.px ? ` width="${o.px}" height="${o.px}"` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-HALF} ${-HALF} ${HALF * 2} ${HALF * 2}"${size} shape-rendering="geometricPrecision">${defs ? `<defs>${defs}</defs>` : ""}${body}</svg>`;
}

export const svgDataUrl = (svg: string) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;

/** Rasterises a design to PNG (base64 without prefix). */
export async function renderPngBase64(d: Design, px = 512): Promise<string> {
  const img = new Image();
  img.src = svgDataUrl(renderSvg(d, { px, uid: "png" }));
  await img.decode();
  const c = document.createElement("canvas");
  c.width = px;
  c.height = px;
  c.getContext("2d")!.drawImage(img, 0, 0, px, px);
  return c.toDataURL("image/png").split(",")[1]!;
}

export const utf8Base64 = (s: string) => {
  const bytes = new TextEncoder().encode(s);
  let bin = "";
  for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(bin);
};
