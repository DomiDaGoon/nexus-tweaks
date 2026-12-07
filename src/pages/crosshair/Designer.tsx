import { t } from "../../lib/i18n";
import { useCallback, useEffect, useMemo, useRef, useState, type MouseEvent as RMouseEvent, type PointerEvent as RPointerEvent, type ReactNode, type WheelEvent as RWheelEvent } from "react";
import {
  ArrowDown, ArrowUp, Copy, Crosshair, Eye, EyeOff, LayoutGrid, ImagePlus, Lock, Magnet, Minus, Plus,
  Redo2, Shapes, Trash2, Type, Undo2, Unlock, CircleDot,
} from "lucide-react";
import {
  classicLayers, HALF, makeDot, makeImage, makeLine, makeShape, makeText, MAX_IMAGE_BYTES, newId, SHAPE_NAMES,
  type Design, type Layer, type LineDir, type ShapeKind,
} from "../../lib/crosshair/model";
import { layerTransform, localBox, renderSvg } from "../../lib/crosshair/render";
import { useFeedback } from "../../components/ui/feedback";
import { Button, Card, Toggle } from "../../components/ui/primitives";

const INPUT = "h-8 w-full rounded-lg border border-(--color-line) bg-black/30 px-2 text-sm outline-none focus:border-violet-400/40";
const SELECT = "h-8 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-2 text-sm text-white";
const BGS = { dark: "#0b0b12", grey: "#6b7280", light: "#e5e7eb" } as const;
type Bg = keyof typeof BGS | "custom";

/* ── layer helpers ─────────────────────────────────────────────────── */

function scaleLayer(l: Layer, f: number): Layer {
  const k = (v: number, min = 0.25) => Math.max(min, Math.round(v * f * 100) / 100);
  switch (l.type) {
    case "line": return { ...l, length: k(l.length, 0), thickness: k(l.thickness), gap: Math.round(l.gap * f * 100) / 100 };
    case "dot": return { ...l, size: k(l.size) };
    case "shape": return { ...l, w: k(l.w, 1), h: k(l.h, 1), inner: k(l.inner, 0), points: l.points.map(([x, y]) => [x * f, y * f] as [number, number]) };
    case "text": return { ...l, size: k(l.size, 2) };
    case "image": return { ...l, w: k(l.w, 1), h: k(l.h, 1) };
  }
}

const dup = (l: Layer, dx = 4): Layer => ({ ...structuredClone(l), id: newId(), name: `${l.name} ${t("copy")}`, x: l.x + dx, y: l.y + dx });

/* ── small form controls ────────────────────────────────────────────── */

function Num({ label, value, onChange, min, max, step = 1, suffix }: { label: string; value: number; onChange: (v: number) => void; min: number; max: number; step?: number; suffix?: string }) {
  return (
    <label className="block text-xs text-(--color-muted)">
      <span className="flex items-center justify-between">
        {label}
        <span className="flex items-center gap-1">
          <input
            type="number" value={Math.round(value * 100) / 100} min={min} max={max} step={step}
            onChange={(e) => {
              const v = Number(e.target.value);
              if (Number.isFinite(v)) onChange(Math.min(max, Math.max(min, v)));
            }}
            className="h-6 w-16 rounded border border-(--color-line) bg-black/30 px-1 text-right text-xs text-white outline-none"
          />
          {suffix && <span className="w-3 text-(--color-faint)">{suffix}</span>}
        </span>
      </span>
      <input type="range" min={min} max={max} step={step} value={value} onChange={(e) => onChange(Number(e.target.value))} className="mt-1 w-full accent-violet-500" />
    </label>
  );
}

function ColorField({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => void }) {
  return (
    <label className="flex items-center justify-between gap-2 text-xs text-(--color-muted)">
      {label}
      <span className="flex items-center gap-2">
        <span className="font-mono text-[11px] text-(--color-faint)">{value.toUpperCase()}</span>
        <input type="color" value={value} onChange={(e) => onChange(e.target.value)} className="h-7 w-9 cursor-pointer rounded border border-(--color-line) bg-transparent" />
      </span>
    </label>
  );
}

function Section({ title, children, right }: { title: string; children: ReactNode; right?: ReactNode }) {
  return (
    <div className="space-y-2.5 border-t border-(--color-line) pt-3 first:border-0 first:pt-0">
      <div className="flex items-center justify-between text-[11px] font-semibold tracking-wider text-(--color-faint) uppercase">
        {title}
        {right}
      </div>
      {children}
    </div>
  );
}

/* ── properties panel ───────────────────────────────────────────────── */

function Props({ layers, patch }: { layers: Layer[]; patch: (f: (l: Layer) => Layer) => void }) {
  const l = layers[0]!;
  const multi = layers.length > 1;
  const set = <K extends string>(key: K, v: unknown) => patch((x) => (key in x ? ({ ...x, [key]: v } as Layer) : x));
  const allLines = layers.every((x) => x.type === "line");

  return (
    <div className="space-y-4">
      {multi && <p className="text-xs text-(--color-muted)">{t("{n} layers selected – changes apply to all.", { n: layers.length })}</p>}
      <Section title={t("General")}>
        {!multi && <input value={l.name} maxLength={40} onChange={(e) => set("name", e.target.value)} className={INPUT} aria-label={t("Name")} />}
        <ColorField label={t("Color")} value={l.color} onChange={(v) => patch((x) => ({ ...x, color: v, glow: { ...x.glow, color: x.glow.color === x.color ? v : x.glow.color } }))} />
        <Num label={t("Opacity")} value={l.opacity * 100} min={0} max={100} suffix="%" onChange={(v) => set("opacity", v / 100)} />
        {!multi && (
          <div className="grid grid-cols-2 gap-3">
            <Num label="X" value={l.x} min={-128} max={128} step={0.5} onChange={(v) => set("x", v)} />
            <Num label="Y" value={l.y} min={-128} max={128} step={0.5} onChange={(v) => set("y", v)} />
          </div>
        )}
        <Num label={t("Rotation")} value={l.rotation} min={-180} max={180} suffix="°" onChange={(v) => set("rotation", v)} />
      </Section>

      {(allLines || (!multi && l.type === "line")) && l.type === "line" && (
        <Section title={t("Line")}>
          {!multi && (
            <select value={l.dir} onChange={(e) => set("dir", e.target.value as LineDir)} className={SELECT} aria-label={t("Direction")}>
              <option value="top">{t("Top line")}</option><option value="bottom">{t("Bottom line")}</option>
              <option value="left">{t("Left line")}</option><option value="right">{t("Right line")}</option>
            </select>
          )}
          <Num label={t("Length")} value={l.length} min={0} max={128} step={0.5} onChange={(v) => set("length", v)} />
          <Num label={t("Thickness")} value={l.thickness} min={0.25} max={32} step={0.25} onChange={(v) => set("thickness", v)} />
          <Num label={t("Gap")} value={l.gap} min={-64} max={128} step={0.5} onChange={(v) => set("gap", v)} />
        </Section>
      )}

      {!multi && l.type === "dot" && (
        <Section title={t("Center dot")}>
          <select value={l.shape} onChange={(e) => set("shape", e.target.value)} className={SELECT} aria-label={t("Shape")}>
            <option value="circle">{t("Circle")}</option><option value="square">{t("Square")}</option><option value="diamond">{t("Diamond")}</option>
          </select>
          <Num label={t("Size")} value={l.size} min={0.25} max={64} step={0.25} onChange={(v) => set("size", v)} />
        </Section>
      )}

      {!multi && l.type === "shape" && (
        <Section title={t("Shape")}>
          <select value={l.kind} onChange={(e) => set("kind", e.target.value as ShapeKind)} className={SELECT} aria-label={t("Shape")}>
            {(Object.keys(SHAPE_NAMES) as ShapeKind[]).map((k) => <option key={k} value={k}>{t(SHAPE_NAMES[k])}</option>)}
          </select>
          {l.kind !== "polygon" && <Num label={t("Width")} value={l.w} min={1} max={256} step={0.5} onChange={(v) => set("w", v)} />}
          {["rectangle", "triangle", "diamond", "circle", "chevron-in", "chevron-out", "t", "cross"].includes(l.kind) && <Num label={t("Height")} value={l.h} min={1} max={256} step={0.5} onChange={(v) => set("h", v)} />}
          {!["arc", "chevron-in", "chevron-out", "t", "cross", "radial"].includes(l.kind) && (
            <label className="flex items-center justify-between text-xs text-(--color-muted)">{t("Filled")}<Toggle checked={l.fill} onChange={(v) => set("fill", v)} label={t("Filled")} /></label>
          )}
          {(!l.fill || ["arc", "chevron-in", "chevron-out", "t", "cross", "radial"].includes(l.kind)) && <Num label={t("Stroke")} value={l.stroke} min={0.25} max={32} step={0.25} onChange={(v) => set("stroke", v)} />}
          {l.kind === "arc" && <Num label={t("Sweep")} value={l.sweep} min={1} max={360} suffix="°" onChange={(v) => set("sweep", v)} />}
          {l.kind === "radial" && (
            <>
              <Num label={t("Arms")} value={l.arms} min={3} max={8} onChange={(v) => set("arms", Math.round(v))} />
              <Num label={t("Inner gap")} value={l.inner} min={0} max={128} step={0.5} onChange={(v) => set("inner", v)} />
            </>
          )}
          {l.kind === "polygon" && (
            <div className="space-y-1.5">
              <p className="text-xs text-(--color-muted)">{t("Points (drag them on the canvas)")}</p>
              {l.points.map(([px, py], i) => (
                <div key={i} className="flex items-center gap-1.5">
                  <span className="w-4 text-[11px] text-(--color-faint)">{i + 1}</span>
                  {[px, py].map((v, j) => (
                    <input key={j} type="number" step={0.5} value={Math.round(v * 100) / 100}
                      onChange={(e) => set("points", l.points.map((p, k) => (k === i ? (j ? [p[0], Number(e.target.value) || 0] : [Number(e.target.value) || 0, p[1]]) : p)))}
                      className="h-7 w-full rounded border border-(--color-line) bg-black/30 px-1 text-xs text-white outline-none" />
                  ))}
                  <button aria-label={t("Remove point")} disabled={l.points.length <= 3} onClick={() => set("points", l.points.filter((_, k) => k !== i))} className="rounded p-1 text-(--color-muted) hover:text-white disabled:opacity-30"><Minus size={12} /></button>
                </div>
              ))}
              <Button size="sm" icon={<Plus size={12} />} disabled={l.points.length >= 64} onClick={() => {
                const a = l.points[l.points.length - 1]!;
                const b = l.points[0]!;
                set("points", [...l.points, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]]);
              }}>{t("Add point")}</Button>
            </div>
          )}
        </Section>
      )}

      {!multi && l.type === "text" && (
        <Section title={t("Text")}>
          <input value={l.text} maxLength={60} onChange={(e) => set("text", e.target.value)} className={INPUT} aria-label={t("Text")} />
          <Num label={t("Font size")} value={l.size} min={2} max={120} onChange={(v) => set("size", v)} />
          <div className="grid grid-cols-2 gap-2">
            <select value={l.font} onChange={(e) => set("font", e.target.value)} className={SELECT} aria-label={t("Font")}>
              <option value="sans">Sans</option><option value="mono">Mono</option><option value="serif">Serif</option>
            </select>
            <select value={l.weight} onChange={(e) => set("weight", Number(e.target.value))} className={SELECT} aria-label={t("Weight")}>
              {[300, 400, 600, 700, 900].map((w) => <option key={w} value={w}>{w}</option>)}
            </select>
          </div>
        </Section>
      )}

      {!multi && l.type === "image" && (
        <Section title={t("Image")}>
          <Num label={t("Width")} value={l.w} min={1} max={256} onChange={(v) => patch((x) => (x.type === "image" ? { ...x, w: v, h: Math.round((x.h * v) / x.w * 100) / 100 } : x))} />
          <Num label={t("Height")} value={l.h} min={1} max={256} onChange={(v) => set("h", v)} />
          <p className="text-[11px] text-(--color-faint)">{t("Width keeps the aspect ratio; height stretches.")}</p>
        </Section>
      )}

      <Section title={t("Outline")} right={<Toggle checked={l.outline.on} onChange={(v) => patch((x) => ({ ...x, outline: { ...x.outline, on: v } }))} label={t("Outline")} />}>
        {l.outline.on && (
          <>
            <ColorField label={t("Color")} value={l.outline.color} onChange={(v) => patch((x) => ({ ...x, outline: { ...x.outline, color: v } }))} />
            <Num label={t("Thickness")} value={l.outline.width} min={0.25} max={10} step={0.25} onChange={(v) => patch((x) => ({ ...x, outline: { ...x.outline, width: v } }))} />
          </>
        )}
      </Section>
      <Section title={t("Glow")} right={<Toggle checked={l.glow.on} onChange={(v) => patch((x) => ({ ...x, glow: { ...x.glow, on: v } }))} label={t("Glow")} />}>
        {l.glow.on && (
          <>
            <ColorField label={t("Color")} value={l.glow.color} onChange={(v) => patch((x) => ({ ...x, glow: { ...x.glow, color: v } }))} />
            <Num label={t("Strength")} value={l.glow.size} min={0.5} max={30} step={0.5} onChange={(v) => patch((x) => ({ ...x, glow: { ...x.glow, size: v } }))} />
          </>
        )}
      </Section>
      <Section title={t("Blur")}>
        <Num label={t("Blur")} value={l.blur} min={0} max={20} step={0.25} onChange={(v) => set("blur", v)} />
      </Section>
    </div>
  );
}

/* ── designer ───────────────────────────────────────────────────────── */

type Drag =
  | { kind: "move"; start: [number, number]; orig: Map<string, [number, number]> }
  | { kind: "scale"; id: string; orig: Layer; d0: number }
  | { kind: "rotate"; id: string }
  | { kind: "point"; id: string; index: number }
  | { kind: "pan"; client: [number, number]; pan: [number, number] }
  | { kind: "marquee"; start: [number, number]; now: [number, number] };

export function Designer({ design, onChange, onUseOverlay, isOverlay }: { design: Design; onChange: (d: Design) => void; onUseOverlay: () => void; isOverlay: boolean }) {
  const fb = useFeedback();
  const [sel, setSel] = useState<string[]>([]);
  const [zoom, setZoom] = useState(2);
  const [pan, setPan] = useState<[number, number]>([0, 0]);
  const [bg, setBg] = useState<Bg>("dark");
  const [customBg, setCustomBg] = useState("#3b4252");
  const [grid, setGrid] = useState(true);
  const [snap, setSnap] = useState(false);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [dragRow, setDragRow] = useState<string | null>(null);
  const past = useRef<Design[]>([]);
  const future = useRef<Design[]>([]);
  const clip = useRef<Layer[]>([]);
  const svgRef = useRef<SVGSVGElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const cur = useRef(design);
  cur.current = design;

  // Reset history when another design is opened.
  useEffect(() => {
    past.current = [];
    future.current = [];
    setSel([]);
  }, [design.id]);

  const commit = useCallback((next: Design, history = true) => {
    if (history) {
      past.current = [...past.current.slice(-99), cur.current];
      future.current = [];
    }
    onChange(next);
  }, [onChange]);

  const setLayers = useCallback((f: (ls: Layer[]) => Layer[], history = true) => commit({ ...cur.current, layers: f(cur.current.layers) }, history), [commit]);
  const patchSel = useCallback((f: (l: Layer) => Layer, history = true) => setLayers((ls) => ls.map((l) => (sel.includes(l.id) ? f(l) : l)), history), [setLayers, sel]);

  const undo = useCallback(() => {
    const p = past.current.pop();
    if (!p) return;
    future.current.push(cur.current);
    onChange(p);
  }, [onChange]);
  const redo = useCallback(() => {
    const f = future.current.pop();
    if (!f) return;
    past.current.push(cur.current);
    onChange(f);
  }, [onChange]);

  const add = (l: Layer) => {
    setLayers((ls) => [...ls, l]);
    setSel([l.id]);
  };
  const duplicateSel = () => {
    const copies = cur.current.layers.filter((l) => sel.includes(l.id)).map((l) => dup(l));
    if (!copies.length) return;
    setLayers((ls) => [...ls, ...copies]);
    setSel(copies.map((c) => c.id));
  };
  const deleteSel = () => {
    const ids = sel.filter((id) => !cur.current.layers.find((l) => l.id === id)?.locked);
    if (!ids.length) return;
    setLayers((ls) => ls.filter((l) => !ids.includes(l.id)));
    setSel([]);
  };
  const moveZ = (dir: 1 | -1) => setLayers((ls) => {
    const out = [...ls];
    const idx = out.map((l, i) => (sel.includes(l.id) ? i : -1)).filter((i) => i >= 0);
    for (const i of dir > 0 ? idx.reverse() : idx) {
      const j = i + dir;
      if (j < 0 || j >= out.length || sel.includes(out[j]!.id)) continue;
      [out[i], out[j]] = [out[j]!, out[i]!];
    }
    return out;
  });

  // keyboard shortcuts
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (el.closest("input, textarea, select, [contenteditable]")) return;
      const ctrl = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (ctrl && k === "z" && !e.shiftKey) { e.preventDefault(); undo(); }
      else if (ctrl && (k === "y" || (k === "z" && e.shiftKey))) { e.preventDefault(); redo(); }
      else if (ctrl && k === "c") { clip.current = cur.current.layers.filter((l) => sel.includes(l.id)).map((l) => structuredClone(l)); }
      else if (ctrl && k === "v") {
        if (!clip.current.length) return;
        e.preventDefault();
        const copies = clip.current.map((l) => dup(l, 6));
        setLayers((ls) => [...ls, ...copies]);
        setSel(copies.map((c) => c.id));
      }
      else if (ctrl && k === "d") { e.preventDefault(); duplicateSel(); }
      else if (ctrl && k === "a") { e.preventDefault(); setSel(cur.current.layers.filter((l) => l.visible && !l.locked).map((l) => l.id)); }
      else if (k === "delete" || k === "backspace") { if (sel.length) { e.preventDefault(); deleteSel(); } }
      else if (k === "escape") { setSel([]); setMenu(null); }
      else if (k.startsWith("arrow") && sel.length) {
        e.preventDefault();
        const step = e.shiftKey ? 5 : 0.5;
        const [dx, dy] = k === "arrowleft" ? [-step, 0] : k === "arrowright" ? [step, 0] : k === "arrowup" ? [0, -step] : [0, step];
        patchSel((l) => (l.locked ? l : { ...l, x: l.x + dx, y: l.y + dy }));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  /* canvas */
  const view = HALF * 2 / zoom;
  const viewBox = `${-view / 2 + pan[0]} ${-view / 2 + pan[1]} ${view} ${view}`;
  const inner = useMemo(() => renderSvg(design, { uid: "ed", interactive: true }).replace(/^<svg[^>]*>|<\/svg>$/g, ""), [design]);

  const toCanvas = (e: { clientX: number; clientY: number }): [number, number] => {
    const svg = svgRef.current!;
    const m = svg.getScreenCTM();
    if (!m) return [0, 0];
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    return [p.x, p.y];
  };
  const snapV = (v: number) => (snap ? Math.round(v / 4) * 4 : Math.round(v * 2) / 2);
  const byId = (id: string) => design.layers.find((l) => l.id === id);

  const onPointerDown = (e: RPointerEvent<SVGSVGElement>) => {
    setMenu(null);
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    if (e.button === 1) {
      e.preventDefault();
      setDrag({ kind: "pan", client: [e.clientX, e.clientY], pan });
      return;
    }
    if (e.button !== 0) return;
    const target = e.target as Element;
    const handle = target.closest("[data-handle]")?.getAttribute("data-handle");
    const p = toCanvas(e);
    if (handle && sel.length === 1) {
      const l = byId(sel[0]!)!;
      past.current = [...past.current.slice(-99), cur.current];
      future.current = [];
      if (handle === "scale") setDrag({ kind: "scale", id: l.id, orig: structuredClone(l), d0: Math.max(1, Math.hypot(p[0] - l.x, p[1] - l.y)) });
      else if (handle === "rotate") setDrag({ kind: "rotate", id: l.id });
      else if (handle.startsWith("pt")) setDrag({ kind: "point", id: l.id, index: Number(handle.slice(2)) });
      return;
    }
    const id = target.closest("[data-layer]")?.getAttribute("data-layer");
    const hit = id ? byId(id) : undefined;
    if (hit && !hit.locked) {
      const nextSel = e.shiftKey ? (sel.includes(hit.id) ? sel.filter((s) => s !== hit.id) : [...sel, hit.id]) : sel.includes(hit.id) ? sel : [hit.id];
      setSel(nextSel);
      past.current = [...past.current.slice(-99), cur.current];
      future.current = [];
      setDrag({ kind: "move", start: p, orig: new Map(design.layers.filter((l) => nextSel.includes(l.id) && !l.locked).map((l) => [l.id, [l.x, l.y]])) });
    } else {
      if (!e.shiftKey) setSel([]);
      setDrag({ kind: "marquee", start: p, now: p });
    }
  };

  const onPointerMove = (e: RPointerEvent<SVGSVGElement>) => {
    if (!drag) return;
    if (drag.kind === "pan") {
      const rect = svgRef.current!.getBoundingClientRect();
      const k = view / rect.width;
      setPan([drag.pan[0] - (e.clientX - drag.client[0]) * k, drag.pan[1] - (e.clientY - drag.client[1]) * k]);
      return;
    }
    const p = toCanvas(e);
    if (drag.kind === "marquee") return setDrag({ ...drag, now: p });
    if (drag.kind === "move") {
      const dx = p[0] - drag.start[0];
      const dy = p[1] - drag.start[1];
      setLayers((ls) => ls.map((l) => {
        const o = drag.orig.get(l.id);
        return o ? { ...l, x: snapV(o[0] + dx), y: snapV(o[1] + dy) } : l;
      }), false);
    } else if (drag.kind === "scale") {
      const o = drag.orig;
      const f = Math.max(0.05, Math.hypot(p[0] - o.x, p[1] - o.y) / drag.d0);
      setLayers((ls) => ls.map((l) => (l.id === drag.id ? { ...scaleLayer(o, f), id: o.id } : l)), false);
    } else if (drag.kind === "rotate") {
      setLayers((ls) => ls.map((l) => {
        if (l.id !== drag.id) return l;
        let a = (Math.atan2(p[1] - l.y, p[0] - l.x) * 180) / Math.PI + 90;
        if (a > 180) a -= 360;
        return { ...l, rotation: e.shiftKey ? Math.round(a / 15) * 15 : Math.round(a) };
      }), false);
    } else if (drag.kind === "point") {
      setLayers((ls) => ls.map((l) => {
        if (l.id !== drag.id || l.type !== "shape") return l;
        const r = (-l.rotation * Math.PI) / 180;
        const lx = p[0] - l.x;
        const ly = p[1] - l.y;
        const pt: [number, number] = [snapV(lx * Math.cos(r) - ly * Math.sin(r)), snapV(lx * Math.sin(r) + ly * Math.cos(r))];
        return { ...l, points: l.points.map((q, i) => (i === drag.index ? pt : q)) };
      }), false);
    }
  };

  const onPointerUp = () => {
    if (drag?.kind === "marquee") {
      const [x1, x2] = [Math.min(drag.start[0], drag.now[0]), Math.max(drag.start[0], drag.now[0])];
      const [y1, y2] = [Math.min(drag.start[1], drag.now[1]), Math.max(drag.start[1], drag.now[1])];
      if (x2 - x1 > 1 || y2 - y1 > 1) {
        const ids = design.layers.filter((l) => l.visible && !l.locked && l.x >= x1 && l.x <= x2 && l.y >= y1 && l.y <= y2).map((l) => l.id);
        setSel((s) => [...new Set([...s, ...ids])]);
      }
    }
    setDrag(null);
  };

  const onWheel = (e: RWheelEvent) => setZoom((z) => Math.min(12, Math.max(0.5, z * Math.pow(1.1, -e.deltaY / 100))));

  const onContext = (e: RMouseEvent) => {
    e.preventDefault();
    const id = (e.target as Element).closest("[data-layer]")?.getAttribute("data-layer");
    if (id && !sel.includes(id)) setSel([id]);
    if (id || sel.length) setMenu({ x: e.clientX, y: e.clientY });
  };

  const addImage = (file: File) => {
    if (!/^image\/(png|jpeg|webp|gif)$/.test(file.type)) return fb.toast("error", t("Only PNG, JPEG, WebP or GIF images."));
    if (file.size > MAX_IMAGE_BYTES) return fb.toast("error", t("The image is too large (max. 2 MB)."));
    const r = new FileReader();
    r.onload = () => {
      const src = String(r.result);
      const img = new Image();
      img.onload = () => {
        const k = 64 / Math.max(img.width, img.height, 1);
        add(makeImage(src, Math.max(1, Math.round(img.width * k)), Math.max(1, Math.round(img.height * k))));
      };
      img.src = src;
    };
    r.readAsDataURL(file);
  };

  const selected = design.layers.filter((l) => sel.includes(l.id));
  const single = selected.length === 1 ? selected[0]! : null;
  const bgColor = bg === "custom" ? customBg : BGS[bg];
  const handleR = 4 / zoom;

  return (
    <div className="grid gap-4 xl:grid-cols-[250px_minmax(0,1fr)_280px]">
      {/* LEFT: tools + layers */}
      <Card title={t("Layers")} icon={<Shapes size={14} />}>
        <div className="grid grid-cols-2 gap-1.5">
          <Button size="sm" icon={<Crosshair size={12} />} onClick={() => {
            const ls = classicLayers();
            setLayers((x) => [...x, ...ls]);
            setSel(ls.map((l) => l.id));
          }}>{t("Classic set")}</Button>
          <Button size="sm" icon={<CircleDot size={12} />} onClick={() => add(makeDot())}>{t("Dot")}</Button>
          <select value="" onChange={(e) => e.target.value && add(makeLine(e.target.value as LineDir))} className={SELECT} aria-label={t("Add line")}>
            <option value="">+ {t("Line")}</option>
            <option value="top">{t("Top line")}</option><option value="bottom">{t("Bottom line")}</option>
            <option value="left">{t("Left line")}</option><option value="right">{t("Right line")}</option>
          </select>
          <select value="" onChange={(e) => e.target.value && add(makeShape(e.target.value as ShapeKind))} className={SELECT} aria-label={t("Add shape")}>
            <option value="">+ {t("Shape")}</option>
            {(Object.keys(SHAPE_NAMES) as ShapeKind[]).map((k) => <option key={k} value={k}>{t(SHAPE_NAMES[k])}</option>)}
          </select>
          <Button size="sm" icon={<Type size={12} />} onClick={() => add(makeText())}>{t("Text")}</Button>
          <Button size="sm" icon={<ImagePlus size={12} />} onClick={() => fileRef.current?.click()}>{t("Image")}</Button>
          <input ref={fileRef} type="file" accept="image/png,image/jpeg,image/webp,image/gif" className="hidden" onChange={(e) => {
            const f = e.target.files?.[0];
            if (f) addImage(f);
            e.target.value = "";
          }} />
        </div>

        <ul className="mt-4 max-h-[420px] space-y-1 overflow-y-auto pr-1">
          {[...design.layers].reverse().map((l) => (
            <li
              key={l.id}
              draggable
              onDragStart={() => setDragRow(l.id)}
              onDragOver={(e) => e.preventDefault()}
              onDrop={() => {
                if (!dragRow || dragRow === l.id) return;
                setLayers((ls) => {
                  const from = ls.findIndex((x) => x.id === dragRow);
                  const moving = ls[from]!;
                  const rest = ls.filter((x) => x.id !== dragRow);
                  const to = rest.findIndex((x) => x.id === l.id);
                  rest.splice(to + 1, 0, moving);
                  return rest;
                });
                setDragRow(null);
              }}
              onClick={(e) => setSel((s) => (e.shiftKey ? (s.includes(l.id) ? s.filter((x) => x !== l.id) : [...s, l.id]) : [l.id]))}
              className={`flex cursor-pointer items-center gap-2 rounded-lg border px-2 py-1.5 text-sm transition-colors ${sel.includes(l.id) ? "border-violet-400/40 bg-violet-500/15" : "border-transparent hover:bg-white/[0.04]"}`}
            >
              <span className="h-3 w-3 shrink-0 rounded-sm border border-white/20" style={{ background: l.color }} />
              {renaming === l.id ? (
                <input autoFocus defaultValue={l.name} maxLength={40} className="h-6 min-w-0 flex-1 rounded bg-black/40 px-1 text-xs outline-none"
                  onBlur={(e) => { setLayers((ls) => ls.map((x) => (x.id === l.id ? { ...x, name: e.target.value.trim() || x.name } : x))); setRenaming(null); }}
                  onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} />
              ) : (
                <span onDoubleClick={() => setRenaming(l.id)} className={`min-w-0 flex-1 truncate ${l.visible ? "" : "opacity-40"}`}>{t(l.name)}</span>
              )}
              <button aria-label={l.visible ? t("Hide") : t("Show")} onClick={(e) => { e.stopPropagation(); setLayers((ls) => ls.map((x) => (x.id === l.id ? { ...x, visible: !x.visible } : x))); }} className="text-(--color-muted) hover:text-white">
                {l.visible ? <Eye size={13} /> : <EyeOff size={13} />}
              </button>
              <button aria-label={l.locked ? t("Unlock") : t("Lock")} onClick={(e) => { e.stopPropagation(); setLayers((ls) => ls.map((x) => (x.id === l.id ? { ...x, locked: !x.locked } : x))); }} className="text-(--color-muted) hover:text-white">
                {l.locked ? <Lock size={13} /> : <Unlock size={13} className="opacity-40" />}
              </button>
            </li>
          ))}
          {!design.layers.length && <li className="py-6 text-center text-xs text-(--color-muted)">{t("Empty – add a layer above.")}</li>}
        </ul>
        <div className="mt-3 flex flex-wrap gap-1.5">
          <Button size="sm" icon={<Copy size={12} />} disabled={!sel.length} onClick={duplicateSel} title="Ctrl+D">{t("Duplicate")}</Button>
          <Button size="sm" icon={<ArrowUp size={12} />} disabled={!sel.length} onClick={() => moveZ(1)} title={t("Bring forward")} />
          <Button size="sm" icon={<ArrowDown size={12} />} disabled={!sel.length} onClick={() => moveZ(-1)} title={t("Send backward")} />
          <Button size="sm" variant="danger" icon={<Trash2 size={12} />} disabled={!sel.length} onClick={deleteSel} title="Delete" />
        </div>
        <p className="mt-3 text-[11px] leading-relaxed text-(--color-faint)">{t("Double-click to rename, drag to reorder, Shift+click for multi-select.")}</p>
      </Card>

      {/* CENTRE: canvas */}
      <Card className="min-w-0">
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <Button size="sm" icon={<Undo2 size={13} />} onClick={undo} disabled={!past.current.length} title="Ctrl+Z" />
          <Button size="sm" icon={<Redo2 size={13} />} onClick={redo} disabled={!future.current.length} title="Ctrl+Y" />
          <span className="mx-1 h-5 w-px bg-(--color-line)" />
          <Button size="sm" icon={<LayoutGrid size={13} />} variant={grid ? "subtle" : "ghost"} onClick={() => setGrid((g) => !g)}>{t("Grid")}</Button>
          <Button size="sm" icon={<Magnet size={13} />} variant={snap ? "subtle" : "ghost"} onClick={() => setSnap((g) => !g)}>{t("Snap")}</Button>
          <span className="mx-1 h-5 w-px bg-(--color-line)" />
          {(["dark", "grey", "light", "custom"] as Bg[]).map((b) => (
            <button key={b} onClick={() => setBg(b)} title={t(b === "dark" ? "Dark background" : b === "grey" ? "Grey background" : b === "light" ? "Light background" : "Custom background")}
              className={`h-6 w-6 rounded-md border ${bg === b ? "border-violet-400" : "border-(--color-line-strong)"}`} style={{ background: b === "custom" ? customBg : BGS[b] }} />
          ))}
          {bg === "custom" && <input type="color" value={customBg} onChange={(e) => setCustomBg(e.target.value)} className="h-6 w-8 cursor-pointer rounded border border-(--color-line) bg-transparent" aria-label={t("Custom background")} />}
          <span className="ml-auto flex items-center gap-1 text-xs text-(--color-muted)">
            <Button size="sm" icon={<Minus size={12} />} onClick={() => setZoom((z) => Math.max(0.5, z / 1.25))} />
            <button onClick={() => { setZoom(2); setPan([0, 0]); }} className="w-12 text-center hover:text-white" title={t("Reset view")}>{Math.round(zoom * 100)}%</button>
            <Button size="sm" icon={<Plus size={12} />} onClick={() => setZoom((z) => Math.min(12, z * 1.25))} />
          </span>
        </div>
        <div className="relative overflow-hidden rounded-xl border border-(--color-line)" style={{ background: bgColor }}>
          <svg
            ref={svgRef}
            viewBox={viewBox}
            className="block aspect-square max-h-[68vh] w-full touch-none select-none"
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={onPointerUp}
            onWheel={onWheel}
            onContextMenu={onContext}
            onAuxClick={(e) => e.preventDefault()}
          >
            {grid && (
              <g stroke={bg === "light" ? "#00000018" : "#ffffff14"} strokeWidth={0.5 / zoom * 2}>
                {Array.from({ length: 33 }, (_, i) => -128 + i * 8).map((v) => (
                  <g key={v}><line x1={v} y1={-128} x2={v} y2={128} /><line x1={-128} y1={v} x2={128} y2={v} /></g>
                ))}
              </g>
            )}
            <g stroke={bg === "light" ? "#7c3aed55" : "#a855f755"} strokeWidth={1 / zoom} strokeDasharray={`${3 / zoom} ${3 / zoom}`}>
              <line x1={-128} y1={0} x2={128} y2={0} /><line x1={0} y1={-128} x2={0} y2={128} />
            </g>
            <rect x={-128} y={-128} width={256} height={256} fill="none" stroke="#ffffff22" strokeWidth={1 / zoom} />
            <g dangerouslySetInnerHTML={{ __html: inner }} />
            {/* selection */}
            {selected.map((l) => {
              const b = localBox(l);
              const pad = 2 / zoom + (l.outline.on ? l.outline.width : 0);
              return (
                <g key={l.id} transform={layerTransform(l)} pointerEvents="none">
                  <rect x={b.x - pad} y={b.y - pad} width={b.w + pad * 2} height={b.h + pad * 2} fill="none" stroke="#c084fc" strokeWidth={1 / zoom} strokeDasharray={`${4 / zoom} ${2 / zoom}`} />
                </g>
              );
            })}
            {single && !single.locked && (() => {
              const b = localBox(single);
              const pad = 2 / zoom + (single.outline.on ? single.outline.width : 0);
              return (
                <g transform={layerTransform(single)}>
                  <line x1={b.x + b.w / 2} y1={b.y - pad} x2={b.x + b.w / 2} y2={b.y - pad - 14 / zoom} stroke="#c084fc" strokeWidth={1 / zoom} pointerEvents="none" />
                  <circle data-handle="rotate" cx={b.x + b.w / 2} cy={b.y - pad - 14 / zoom} r={handleR} fill="#0b0b12" stroke="#c084fc" strokeWidth={1.5 / zoom} className="cursor-grab" />
                  <rect data-handle="scale" x={b.x + b.w + pad - handleR} y={b.y + b.h + pad - handleR} width={handleR * 2} height={handleR * 2} fill="#c084fc" className="cursor-nwse-resize" />
                  {single.type === "shape" && single.kind === "polygon" && single.points.map(([px, py], i) => (
                    <circle key={i} data-handle={`pt${i}`} cx={px} cy={py} r={handleR * 0.9} fill="#22d3ee" stroke="#0b0b12" strokeWidth={1 / zoom} className="cursor-move" />
                  ))}
                </g>
              );
            })()}
            {drag?.kind === "marquee" && (
              <rect x={Math.min(drag.start[0], drag.now[0])} y={Math.min(drag.start[1], drag.now[1])} width={Math.abs(drag.now[0] - drag.start[0])} height={Math.abs(drag.now[1] - drag.start[1])}
                fill="#a855f71a" stroke="#c084fc" strokeWidth={1 / zoom} pointerEvents="none" />
            )}
          </svg>
          {menu && (
            <div className="fixed z-50 min-w-44 rounded-xl border border-(--color-line-strong) bg-(--color-surface-2) p-1 text-sm shadow-2xl" style={{ left: menu.x, top: menu.y }} onMouseLeave={() => setMenu(null)}>
              {[
                [t("Duplicate"), duplicateSel],
                [t("Bring forward"), () => moveZ(1)],
                [t("Send backward"), () => moveZ(-1)],
                [t("Center"), () => patchSel((l) => ({ ...l, x: 0, y: 0 }))],
                [t("Lock / unlock"), () => patchSel((l) => ({ ...l, locked: !l.locked }))],
                [t("Hide"), () => patchSel((l) => ({ ...l, visible: false }))],
                [t("Delete"), deleteSel],
              ].map(([label, fn]) => (
                <button key={label as string} onClick={() => { (fn as () => void)(); setMenu(null); }} className="block w-full rounded-lg px-3 py-1.5 text-left hover:bg-white/[0.07]">{label as string}</button>
              ))}
            </div>
          )}
        </div>
        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 text-[11px] text-(--color-faint)">
          <span>{t("Wheel = zoom · middle mouse = pan · drag = move · corner = size · circle = rotate (Shift = 15°)")}</span>
          <Button size="sm" variant={isOverlay ? "subtle" : "primary"} icon={<Crosshair size={12} />} onClick={onUseOverlay}>
            {isOverlay ? t("Shown as overlay") : t("Use as overlay")}
          </Button>
        </div>
      </Card>

      {/* RIGHT: properties */}
      <Card title={t("Properties")}>
        {selected.length ? (
          <Props layers={selected} patch={(f) => patchSel(f)} />
        ) : (
          <p className="text-sm text-(--color-muted)">{t("Select a layer on the canvas or in the list to edit it.")}</p>
        )}
      </Card>
    </div>
  );
}
