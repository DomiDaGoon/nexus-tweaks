/**
 * Crosshair Lab – data model.
 * Coordinates are in canvas units with (0,0) at the screen centre; the canvas spans -128…128.
 * One model is used everywhere: designer, thumbnails, export and the desktop overlay.
 */

export const FORMAT_VERSION = 1;
export const CANVAS = 256;
export const HALF = CANVAS / 2;

export type LayerType = "line" | "dot" | "shape" | "text" | "image";
export type LineDir = "top" | "bottom" | "left" | "right";
export type DotShape = "circle" | "square" | "diamond";
export type ShapeKind =
  | "circle" | "square" | "rectangle" | "triangle" | "diamond" | "arc" | "halfcircle"
  | "chevron-in" | "chevron-out" | "t" | "cross" | "star" | "radial" | "polygon";

export interface Outline { on: boolean; color: string; width: number }
export interface Glow { on: boolean; color: string; size: number }

interface Base {
  id: string;
  name: string;
  visible: boolean;
  locked: boolean;
  x: number;
  y: number;
  rotation: number;
  opacity: number;
  color: string;
  outline: Outline;
  glow: Glow;
  /** Gaussian blur in units (0 = sharp). */
  blur: number;
}

export interface LineLayer extends Base { type: "line"; dir: LineDir; length: number; thickness: number; gap: number }
export interface DotLayer extends Base { type: "dot"; size: number; shape: DotShape }
export interface ShapeLayer extends Base {
  type: "shape"; kind: ShapeKind; w: number; h: number;
  /** Filled or only the outline stroke. */
  fill: boolean;
  /** Stroke width for outline-only shapes, chevrons, crosses, radial arms. */
  stroke: number;
  /** Arc sweep in degrees (arc). */
  sweep: number;
  /** Radial arms 3–8 and inner gap (radial). */
  arms: number;
  inner: number;
  /** Custom polygon points relative to the layer position. */
  points: Array<[number, number]>;
}
export interface TextLayer extends Base { type: "text"; text: string; size: number; weight: number; font: "sans" | "mono" | "serif" }
export interface ImageLayer extends Base { type: "image"; src: string; w: number; h: number }

export type Layer = LineLayer | DotLayer | ShapeLayer | TextLayer | ImageLayer;

export interface Design {
  v: number;
  id: string;
  name: string;
  createdMs: number;
  updatedMs: number;
  favorite: boolean;
  layers: Layer[];
}

export interface Library {
  v: number;
  designs: Design[];
  recent: string[];
}

export const newId = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36).slice(-4);

const base = (name: string, over: Partial<Base> = {}): Base => ({
  id: newId(), name, visible: true, locked: false, x: 0, y: 0, rotation: 0, opacity: 1, color: "#00ff88",
  outline: { on: true, color: "#000000", width: 1 }, glow: { on: false, color: "#00ff88", size: 3 }, blur: 0, ...over,
});

export function makeLine(dir: LineDir, over: Partial<LineLayer> = {}): LineLayer {
  const names: Record<LineDir, string> = { top: "Top line", bottom: "Bottom line", left: "Left line", right: "Right line" };
  return { ...base(names[dir]), type: "line", dir, length: 8, thickness: 2, gap: 4, ...over };
}
export function makeDot(over: Partial<DotLayer> = {}): DotLayer {
  return { ...base("Center dot"), type: "dot", size: 2, shape: "circle", ...over };
}
export function makeShape(kind: ShapeKind, over: Partial<ShapeLayer> = {}): ShapeLayer {
  const outlineOnly = ["arc", "chevron-in", "chevron-out", "t", "cross", "radial"].includes(kind);
  return {
    ...base(SHAPE_NAMES[kind]), type: "shape", kind, w: 24, h: kind === "rectangle" ? 12 : 24, fill: !outlineOnly && kind !== "circle",
    stroke: 2, sweep: 90, arms: 4, inner: 6,
    points: [[0, -12], [12, 8], [-12, 8]], ...over,
  };
}
export function makeText(over: Partial<TextLayer> = {}): TextLayer {
  return { ...base("Text"), type: "text", text: "WRATH", size: 14, weight: 700, font: "sans", y: 30, ...over };
}
export function makeImage(src: string, w: number, h: number): ImageLayer {
  return { ...base("Image"), type: "image", src, w, h, outline: { on: false, color: "#000000", width: 1 } };
}

export const SHAPE_NAMES: Record<ShapeKind, string> = {
  circle: "Circle", square: "Square", rectangle: "Rectangle", triangle: "Triangle", diamond: "Diamond", arc: "Arc",
  halfcircle: "Half circle", "chevron-in": "Chevron in", "chevron-out": "Chevron out", t: "T shape", cross: "Cross",
  star: "Star", radial: "Radial", polygon: "Custom polygon",
};

/** Classic four-line crosshair with a centre dot. */
export function classicLayers(): Layer[] {
  return [makeLine("top"), makeLine("bottom"), makeLine("left"), makeLine("right"), makeDot()];
}

export function newDesign(name: string, layers: Layer[] = classicLayers()): Design {
  const now = Date.now();
  return { v: FORMAT_VERSION, id: newId(), name, createdMs: now, updatedMs: now, favorite: false, layers };
}

/** Ready-made starting points. */
export function presets(): Design[] {
  const green = classicLayers();
  const dotOnly = [makeDot({ size: 4 })];
  const circle = [makeShape("circle", { w: 20, h: 20, fill: false, stroke: 1.5, name: "Outer ring" }), makeDot({ size: 2 })];
  const tShape = [makeLine("bottom"), makeLine("left"), makeLine("right"), makeDot()];
  return [
    newDesign("Classic", green),
    newDesign("Dot", dotOnly),
    newDesign("Circle dot", circle),
    newDesign("T crosshair", tShape),
  ];
}

/* ── validation (imports and stored data are untrusted) ─────────────── */

const HEX = /^#[0-9a-f]{6}$/i;
const IMG = /^data:image\/(png|jpeg|webp|gif);base64,[a-z0-9+/=]+$/i;
const num = (v: unknown, min: number, max: number, def: number) => (typeof v === "number" && Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : def);
const str = (v: unknown, max: number, def: string) => (typeof v === "string" ? v.slice(0, max) : def);
const col = (v: unknown, def: string) => (typeof v === "string" && HEX.test(v) ? v : def);
const pick = <T extends string>(v: unknown, list: readonly T[], def: T): T => (list.includes(v as T) ? (v as T) : def);

export const MAX_IMAGE_BYTES = 2 * 1024 * 1024;

function cleanLayer(raw: unknown): Layer | null {
  if (!raw || typeof raw !== "object") return null;
  const r = raw as Record<string, unknown>;
  const o = (r.outline ?? {}) as Record<string, unknown>;
  const g = (r.glow ?? {}) as Record<string, unknown>;
  const b: Base = {
    id: str(r.id, 40, newId()) || newId(), name: str(r.name, 40, "Layer"), visible: r.visible !== false, locked: r.locked === true,
    x: num(r.x, -500, 500, 0), y: num(r.y, -500, 500, 0), rotation: num(r.rotation, -360, 360, 0), opacity: num(r.opacity, 0, 1, 1),
    color: col(r.color, "#00ff88"), blur: num(r.blur, 0, 20, 0),
    outline: { on: o.on === true, color: col(o.color, "#000000"), width: num(o.width, 0, 10, 1) },
    glow: { on: g.on === true, color: col(g.color, "#00ff88"), size: num(g.size, 0, 30, 3) },
  };
  switch (r.type) {
    case "line":
      return { ...b, type: "line", dir: pick(r.dir, ["top", "bottom", "left", "right"] as const, "top"), length: num(r.length, 0, 200, 8), thickness: num(r.thickness, 0.25, 100, 2), gap: num(r.gap, -200, 200, 4) };
    case "dot":
      return { ...b, type: "dot", size: num(r.size, 0.25, 200, 2), shape: pick(r.shape, ["circle", "square", "diamond"] as const, "circle") };
    case "shape": {
      const pts = Array.isArray(r.points)
        ? (r.points as unknown[]).slice(0, 64).filter((p): p is [number, number] => Array.isArray(p) && p.length === 2 && p.every((n) => typeof n === "number" && Number.isFinite(n))).map(([x, y]) => [num(x, -300, 300, 0), num(y, -300, 300, 0)] as [number, number])
        : [];
      return {
        ...b, type: "shape", kind: pick(r.kind, Object.keys(SHAPE_NAMES) as ShapeKind[], "circle"), w: num(r.w, 1, 400, 24), h: num(r.h, 1, 400, 24),
        fill: r.fill === true, stroke: num(r.stroke, 0.25, 50, 2), sweep: num(r.sweep, 1, 360, 90), arms: Math.round(num(r.arms, 3, 8, 4)),
        inner: num(r.inner, 0, 200, 6), points: pts.length >= 3 ? pts : [[0, -12], [12, 8], [-12, 8]],
      };
    }
    case "text":
      return { ...b, type: "text", text: str(r.text, 60, "Text"), size: num(r.size, 2, 120, 14), weight: num(r.weight, 100, 900, 700), font: pick(r.font, ["sans", "mono", "serif"] as const, "sans") };
    case "image": {
      const src = typeof r.src === "string" && IMG.test(r.src) && r.src.length <= MAX_IMAGE_BYTES * 1.4 ? r.src : null;
      return src ? { ...b, type: "image", src, w: num(r.w, 1, 400, 32), h: num(r.h, 1, 400, 32) } : null;
    }
  }
  return null;
}

/** Validates one design. Throws with a readable message if it isn't one. */
export function cleanDesign(raw: unknown): { design: Design; dropped: number } {
  if (!raw || typeof raw !== "object") throw new Error("This file is not a WRATH crosshair.");
  const r = raw as Record<string, unknown>;
  if (typeof r.v !== "number" || !Array.isArray(r.layers)) throw new Error("This file is not a WRATH crosshair.");
  if (r.v > FORMAT_VERSION) throw new Error("This crosshair was made with a newer WRATH version – please update first.");
  const all = (r.layers as unknown[]).slice(0, 200);
  const layers = all.map(cleanLayer).filter((l): l is Layer => !!l);
  const now = Date.now();
  return {
    design: {
      v: FORMAT_VERSION, id: str(r.id, 40, newId()) || newId(), name: str(r.name, 40, "Crosshair") || "Crosshair",
      createdMs: num(r.createdMs, 0, 1e14, now), updatedMs: num(r.updatedMs, 0, 1e14, now), favorite: r.favorite === true, layers,
    },
    dropped: (r.layers as unknown[]).length - layers.length,
  };
}

export function cleanLibrary(raw: unknown): Library {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const designs: Design[] = [];
  if (Array.isArray(r.designs)) {
    for (const d of r.designs.slice(0, 500)) {
      try {
        designs.push(cleanDesign(d).design);
      } catch {
        /* skip broken entry */
      }
    }
  }
  const ids = new Set(designs.map((d) => d.id));
  const recent = Array.isArray(r.recent) ? (r.recent as unknown[]).filter((x): x is string => typeof x === "string" && ids.has(x)).slice(0, 12) : [];
  return { v: FORMAT_VERSION, designs, recent };
}
