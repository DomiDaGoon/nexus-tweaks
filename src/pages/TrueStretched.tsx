import { useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Download, ExternalLink, Maximize2, Monitor, Pencil, Plus, RotateCcw, Star, Trash2, Upload, Zap } from "lucide-react";
import { api, isTauri, type DisplayInfo, type DisplayMode, type PendingDisplay, type ScalingMode } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Tabs } from "../components/ui/primitives";
import { Modal, useFeedback } from "../components/ui/feedback";

/* ── Rechenhelfer (spiegeln src-tauri/src/logic/display.rs) ─────── */

function gcd(a: number, b: number): number {
  return b === 0 ? a : gcd(b, a % b);
}
export function aspectLabel(w: number, h: number): string {
  if (!w || !h) return "–";
  const r = w / h;
  const known: Array<[string, number]> = [["32:9", 32 / 9], ["21:9", 64 / 27], ["16:9", 16 / 9], ["16:10", 1.6], ["3:2", 1.5], ["4:3", 4 / 3], ["5:4", 1.25], ["1:1", 1]];
  const k = known.find(([, v]) => Math.abs(r - v) < 0.012);
  if (k) return k[0];
  const g = gcd(w, h);
  return `${w / g}:${h / g}`;
}
function calc(w: number, h: number, native: DisplayMode | null) {
  const nw = native?.width ?? w;
  const nh = native?.height ?? h;
  const r = w / h;
  const nr = nw / nh;
  return {
    aspect: aspectLabel(w, h),
    pixels: w * h,
    pixelPercent: ((w * h) / (nw * nh)) * 100,
    stretch: nr / r,
    needsScaling: Math.abs(r - nr) > 0.01,
  };
}
const fmt = (m: DisplayMode | null) => (m ? `${m.width} × ${m.height} @ ${m.hz} Hz` : "–");
const same = (a: DisplayMode | null, b: DisplayMode | null) => !!a && !!b && a.width === b.width && a.height === b.height && a.hz === b.hz;

interface Selected { id: string; name: string; width: number; height: number; refresh: number | null }

const SCALING: Array<{ id: ScalingMode; label: string; hint: string }> = [
  { id: "stretch", label: "Strecken (Vollbild)", hint: "Bild füllt den ganzen Monitor – „True Stretched“." },
  { id: "center", label: "Zentriert (schwarze Ränder)", hint: "Originalgröße mittig, ohne Verzerrung." },
  { id: "default", label: "Monitor-Standard", hint: "Der Monitor entscheidet (oft Seitenverhältnis beibehalten)." },
  { id: "keep", label: "Nicht ändern", hint: "Aktuelle Skalierung des Treibers beibehalten." },
];

export function TrueStretched() {
  const { system } = useApp();
  const fb = useFeedback();
  const displays = useLoad(() => api.listDisplays());
  const presets = useLoad(() => api.listDisplayPresets());
  const [device, setDevice] = useState<string | null>(null);
  const [tab, setTab] = useState<string>("Popular Stretched");
  const [sel, setSel] = useState<Selected | null>(null);
  const [scaling, setScaling] = useState<ScalingMode>("stretch");
  const [hz, setHz] = useState<number | null>(null);
  const [pending, setPending] = useState<PendingDisplay | null>(null);
  const [editor, setEditor] = useState<null | { id?: string; name: string; width: string; height: string; refresh: string; category: string; newCategory: string; comment: string }>(null);
  const [busy, setBusy] = useState(false);

  const disp: DisplayInfo | null = displays.data?.find((d) => d.device === device) ?? displays.data?.[0] ?? null;
  const native = disp?.native ?? null;

  useEffect(() => {
    if (!isTauri()) return;
    let un: (() => void) | undefined;
    listen<string>("wrath://display-reverted", (e) => {
      fb.toast("warn", e.payload);
      setPending(null);
      void displays.reload();
    }).then((u) => (un = u));
    return () => un?.();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const hzFor = (w: number, h: number) => [...new Set((disp?.modes ?? []).filter((m) => m.width === w && m.height === h).map((m) => m.hz))].sort((a, b) => b - a);

  const allPresets = useMemo(() => {
    const p = presets.data;
    if (!p) return [];
    const nat = native ? [{ id: "native", name: `Größte angebotene (${native.width} × ${native.height})`, width: native.width, height: native.height, refresh: null as number | null, category: "Native Resolution", comment: "", custom: false }] : [];
    return [
      ...nat,
      ...p.builtin.map((b) => ({ ...b, refresh: null as number | null, comment: "", custom: false })),
      ...p.custom.map((c) => ({ ...c, custom: true })),
    ];
  }, [presets.data, native]);

  const tabs = useMemo(() => {
    const cats = presets.data?.categories ?? [];
    return ["Favoriten", "Alle Modi", ...cats.slice(0, 5), "Native Resolution", ...cats.slice(5)];
  }, [presets.data]);

  /** Jede Auflösung, die der Treiber für diesen Bildschirm anbietet – z. B. um zur normalen zurückzukehren. */
  const modePresets = useMemo(() => {
    const seen = new Set<string>();
    const out: Array<{ id: string; name: string; width: number; height: number; refresh: number | null; category: string; comment: string; custom: boolean }> = [];
    for (const m of disp?.modes ?? []) {
      const key = `${m.width}x${m.height}`;
      if (seen.has(key)) continue;
      seen.add(key);
      const tags = [
        disp?.saved && disp.saved.width === m.width && disp.saved.height === m.height ? "gespeichert" : "",
        disp?.current && disp.current.width === m.width && disp.current.height === m.height ? "aktuell" : "",
      ].filter(Boolean).join(", ");
      out.push({ id: `mode-${key}`, name: `${m.width} × ${m.height}`, width: m.width, height: m.height, refresh: null, category: "Alle Modi", comment: tags, custom: false });
    }
    return out;
  }, [disp]);

  const visible = tab === "Alle Modi" ? modePresets : allPresets.filter((p) => (tab === "Favoriten" ? presets.data?.favorites.includes(p.id) : p.category === tab));

  const choose = (p: Selected) => {
    setSel(p);
    const avail = hzFor(p.width, p.height);
    setHz(p.refresh && avail.includes(p.refresh) ? p.refresh : avail[0] ?? null);
  };

  const apply = async () => {
    if (!disp || !sel) return;
    const ok = await fb.confirm({
      title: `${sel.width} × ${sel.height} testen?`,
      body: (
        <>
          Die Auflösung wird <b>vorübergehend</b> gesetzt. Der Bildschirm kann kurz schwarz werden.
          Bestätigst du nicht innerhalb von <b>15 Sekunden</b>, stellt WRATH die vorherige Auflösung automatisch wieder her – auch wenn die Oberfläche nicht mehr reagiert.
          Spätestens ein Neustart stellt die gespeicherte Auflösung immer wieder her.
        </>
      ),
      confirmLabel: "Testen",
    });
    if (!ok) return;
    setBusy(true);
    const p = await fb.run(() => api.displayApply(disp.device, sel.width, sel.height, hz, scaling));
    setBusy(false);
    if (p) setPending(p);
  };

  const finish = async (mode: "persist" | "temp" | "revert") => {
    if (!pending) return;
    const tk = pending.token;
    setPending(null);
    const r =
      mode === "revert"
        ? await fb.run(() => api.displayRevert(tk), "Vorherige Auflösung wiederhergestellt.")
        : await fb.run(
            () => api.displayConfirm(tk, mode === "persist"),
            mode === "persist" ? "Auflösung dauerhaft gespeichert – im Restore Center rückgängig machbar." : "Auflösung behalten bis zum nächsten Neustart.",
          );
    if (r) displays.set(r);
  };

  const restoreSaved = async () => {
    if (!disp) return;
    const r = await fb.run(() => api.displayRestoreSaved(disp.device), "Gespeicherte Auflösung wiederhergestellt.");
    if (r) displays.set(r);
  };

  const saveEditor = async () => {
    if (!editor) return;
    const category = editor.category === "__new" ? editor.newCategory : editor.category;
    const r = await fb.run(
      () => api.saveDisplayPreset({ id: editor.id, name: editor.name, width: Number(editor.width), height: Number(editor.height), refresh: editor.refresh ? Number(editor.refresh) : null, category, comment: editor.comment }),
      "Preset gespeichert.",
    );
    if (r) {
      presets.set(r);
      setTab(category);
      setEditor(null);
    }
  };

  const vendor = system?.gpus.find((g) => g.vendor !== "other")?.vendor ?? system?.gpus[0]?.vendor ?? "other";
  const custom = editor ? calc(Number(editor.width) || 0, Number(editor.height) || 0, native) : null;
  const selCalc = sel ? calc(sel.width, sel.height, native) : null;

  return (
    <div className="mx-auto max-w-7xl space-y-4">
      <PageHeader title="True Stretched" subtitle="Systemweite Auflösungen und Stretched – für Desktop und Spiele, mit automatischer Rückstellung." icon={<Maximize2 size={20} />}
        action={
          <div className="flex gap-2">
            <Button size="sm" icon={<Upload size={12} />} onClick={async () => { const r = await fb.run(() => api.importDisplayPresets()); if (r) { presets.set(r); fb.toast("success", "Presets importiert."); } }}>Importieren</Button>
            <Button size="sm" icon={<Download size={12} />} onClick={() => fb.run(() => api.exportDisplayPresets(), (p) => `Exportiert: ${p}`)}>Exportieren</Button>
          </div>
        } />

      {displays.error && <ErrorNote message={displays.error} />}
      {displays.loading && !displays.data && <Spinner label="Erkenne Bildschirme…" />}

      {displays.data && (
        <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
          {displays.data.map((d, i) => {
            const active = d.device === disp?.device;
            return (
              <button key={d.device} onClick={() => setDevice(d.device)}
                className={`glass p-4 text-left transition-colors ${active ? "border-violet-400/50 bg-violet-500/10" : "hover:bg-white/[0.03]"}`}>
                <div className="mb-2 flex items-center gap-2">
                  <Monitor size={16} className="text-violet-300" />
                  <span className="font-semibold">Bildschirm {i + 1}</span>
                  {d.primary && <Pill color="violet">Hauptbildschirm</Pill>}
                </div>
                <p className="truncate text-xs text-(--color-muted)">{d.monitor ?? "Monitor-Modell nicht gemeldet"} · {d.adapter}</p>
                <p className="mt-2 text-sm">Aktuell: <b>{fmt(d.current)}</b></p>
                <p className="text-xs text-(--color-faint)">Nativ (vermutet): {fmt(d.native)} · {d.modes.length} Modi</p>
              </button>
            );
          })}
        </div>
      )}

      {disp && !same(disp.current, disp.saved) && (
        <InfoNote tone="warn">
          Auf diesem Bildschirm ist eine <b>vorübergehende</b> Auflösung aktiv ({fmt(disp.current)}). Gespeichert ist {fmt(disp.saved)} – sie kommt nach einem Neustart zurück.
          <Button size="sm" className="ml-3" icon={<RotateCcw size={12} />} onClick={restoreSaved}>Jetzt zurück zur gespeicherten</Button>
        </InfoNote>
      )}

      {disp && (
        <div className="grid gap-4 xl:grid-cols-[1fr_380px]">
          <Card title="Preset Library" action={<Button size="sm" icon={<Plus size={12} />} onClick={() => setEditor({ name: "", width: "1440", height: "1080", refresh: "", category: "Custom", newCategory: "", comment: "" })}>Eigene Auflösung</Button>}>
            <Tabs tabs={tabs.map((t) => ({ id: t, label: t, count: t === "Favoriten" ? presets.data?.favorites.length : t === "Alle Modi" ? modePresets.length : allPresets.filter((p) => p.category === t).length }))} active={tab} onChange={setTab} />
            {visible.length === 0 ? <Empty>{tab === "Favoriten" ? "Noch keine Favoriten – markiere Presets mit dem Stern." : "Keine Presets in dieser Kategorie."}</Empty> : (
              <div className="divide-y divide-(--color-line)">
                {visible.map((p) => {
                  const hzs = hzFor(p.width, p.height);
                  const c = calc(p.width, p.height, native);
                  const fav = presets.data?.favorites.includes(p.id);
                  const isSel = sel?.id === p.id;
                  return (
                    <div key={p.id} className={`flex flex-wrap items-center gap-3 py-2.5 ${isSel ? "bg-violet-500/5" : ""}`}>
                      <button onClick={async () => { const r = await fb.run(() => api.toggleDisplayFavorite(p.id)); if (r) presets.set(r); }} className={fav ? "text-amber-300" : "text-(--color-faint) hover:text-amber-200"} aria-label="Favorit">
                        <Star size={15} fill={fav ? "currentColor" : "none"} />
                      </button>
                      <div className="min-w-44 flex-1">
                        <p className="font-medium">{p.name}</p>
                        <p className="text-xs text-(--color-faint)">{p.width} × {p.height} · {c.aspect} · {c.pixelPercent.toFixed(0)} % Pixel{p.comment ? ` · ${p.comment}` : ""}</p>
                      </div>
                      {hzs.length > 0 ? <Pill color="green" title={`${hzs.join(", ")} Hz`}>Unterstützt · bis {hzs[0]} Hz</Pill> : <Pill color="red" title="Der Treiber bietet diese Auflösung für diesen Bildschirm nicht an">Nicht angeboten</Pill>}
                      {p.custom && (
                        <>
                          <button className="text-(--color-faint) hover:text-white" title="Bearbeiten" onClick={() => setEditor({ id: p.id, name: p.name, width: String(p.width), height: String(p.height), refresh: p.refresh ? String(p.refresh) : "", category: p.category, newCategory: "", comment: p.comment })}><Pencil size={14} /></button>
                          <button className="text-(--color-faint) hover:text-red-300" title="Löschen" onClick={async () => { if (await fb.confirm({ title: `„${p.name}“ löschen?`, body: "Nur das Preset wird gelöscht.", confirmLabel: "Löschen", danger: true })) { const r = await fb.run(() => api.deleteDisplayPreset(p.id)); if (r) presets.set(r); } }}><Trash2 size={14} /></button>
                        </>
                      )}
                      <Button size="sm" variant={isSel ? "primary" : "ghost"} disabled={hzs.length === 0} onClick={() => choose(p)}>{isSel ? "Ausgewählt" : "Auswählen"}</Button>
                    </div>
                  );
                })}
              </div>
            )}
          </Card>

          <div className="space-y-4">
            <Card title="Vorschau & Anwenden">
              <Preview native={native} sel={sel} scaling={scaling} />
              {sel && selCalc ? (
                <div className="mt-4 space-y-3 text-sm">
                  <div className="grid grid-cols-2 gap-2 text-xs">
                    <span className="text-(--color-muted)">Auflösung</span><b className="text-right">{sel.width} × {sel.height}</b>
                    <span className="text-(--color-muted)">Seitenverhältnis</span><b className="text-right">{selCalc.aspect} (nativ {native ? aspectLabel(native.width, native.height) : "–"})</b>
                    <span className="text-(--color-muted)">Pixel</span><b className="text-right">{(selCalc.pixels / 1e6).toFixed(2)} MP · {selCalc.pixelPercent.toFixed(0)} %</b>
                    <span className="text-(--color-muted)">Horizontale Streckung</span><b className="text-right">{selCalc.needsScaling ? `${((selCalc.stretch - 1) * 100).toFixed(0)} % breiter` : "keine"}</b>
                  </div>
                  <label className="block text-xs text-(--color-muted)">Bildwiederholrate
                    <select value={hz ?? ""} onChange={(e) => setHz(Number(e.target.value))} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
                      {hzFor(sel.width, sel.height).map((h) => <option key={h} value={h}>{h} Hz</option>)}
                    </select>
                  </label>
                  <label className="block text-xs text-(--color-muted)">Skalierung (Windows)
                    <select value={scaling} onChange={(e) => setScaling(e.target.value as ScalingMode)} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
                      {SCALING.map((s) => <option key={s.id} value={s.id}>{s.label}</option>)}
                    </select>
                    <span className="mt-1 block text-(--color-faint)">{SCALING.find((s) => s.id === scaling)?.hint} Viele Treiber übersteuern das – dann im Treiber-Panel „Vollbild“ einstellen (Anleitung unten).</span>
                  </label>
                  <Button variant="primary" className="w-full" icon={<Zap size={14} />} busy={busy} onClick={apply}>Testen (15 s)</Button>
                </div>
              ) : <p className="mt-3 text-sm text-(--color-faint)">Wähle links ein Preset.</p>}
            </Card>
          </div>
        </div>
      )}

      <div className="grid gap-4 lg:grid-cols-2">
        <Card title="GPU-Skalierung einrichten">
          <GpuGuide vendor={vendor} />
        </Card>
        <Card title="In Spielen nutzen">
          <ul className="space-y-2 text-sm text-(--color-muted)">
            <li><b className="text-white">Grundprinzip:</b> Spiel im <i>Vollbild</i> auf dieselbe Auflösung stellen (oder „Fenster-Vollbild“, dann zählt die Desktop-Auflösung). Gestreckt wird durch die GPU-/Monitor-Skalierung „Vollbild“.</li>
            <li><b className="text-white">Fortnite:</b> Vollbild + gleiche Auflösung. Fortnite setzt die Auflösung gern zurück – die dauerhafte Einrichtung über die Konfigurationsdatei kommt mit dem Modul „Potato Graphics“.</li>
            <li><b className="text-white">Counter-Strike 2:</b> Im Spiel 4:3-Auflösung und Modus „Gestreckt“ wählen.</li>
            <li><b className="text-white">Rocket League / Apex / Minecraft:</b> Vollbild + gleiche Auflösung im Spiel; Ergebnis hängt von der GPU-Skalierung ab.</li>
            <li><b className="text-white">Valorant:</b> Das Bild lässt sich strecken, das Sichtfeld bleibt aber gleich – rein optisch, kein spielerischer Vorteil.</li>
          </ul>
          <p className="mt-3 text-xs text-(--color-faint)">WRATH verändert dafür keine Spieldateien und keine Anti-Cheat-Komponenten.</p>
        </Card>
      </div>

      <Modal open={!!editor} onClose={() => setEditor(null)} title={editor?.id ? "Preset bearbeiten" : "Eigene Auflösung"}>
        {editor && (
          <div className="space-y-3 text-sm">
            <div className="grid grid-cols-3 gap-2">
              <Field label="Breite" value={editor.width} onChange={(v) => setEditor({ ...editor, width: v.replace(/\D/g, "") })} />
              <Field label="Höhe" value={editor.height} onChange={(v) => setEditor({ ...editor, height: v.replace(/\D/g, "") })} />
              <Field label="Hz (optional)" value={editor.refresh} onChange={(v) => setEditor({ ...editor, refresh: v.replace(/\D/g, "") })} />
            </div>
            <Field label="Name" value={editor.name} onChange={(v) => setEditor({ ...editor, name: v })} placeholder="z. B. Mein Stretched" />
            <label className="block text-xs text-(--color-muted)">Kategorie
              <select value={editor.category} onChange={(e) => setEditor({ ...editor, category: e.target.value })} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
                {(presets.data?.categories ?? ["Custom"]).map((c) => <option key={c} value={c}>{c}</option>)}
                <option value="__new">+ Neue Kategorie…</option>
              </select>
            </label>
            {editor.category === "__new" && <Field label="Neue Kategorie" value={editor.newCategory} onChange={(v) => setEditor({ ...editor, newCategory: v })} />}
            <Field label="Kommentar (optional)" value={editor.comment} onChange={(v) => setEditor({ ...editor, comment: v })} />
            {custom && Number(editor.width) > 0 && Number(editor.height) > 0 && (
              <div className="rounded-lg bg-black/25 p-3 text-xs">
                <p>Seitenverhältnis <b>{custom.aspect}</b> · {(custom.pixels / 1e6).toFixed(2)} MP · {custom.pixelPercent.toFixed(0)} % der nativen Pixel · Streckung {custom.needsScaling ? `${((custom.stretch - 1) * 100).toFixed(0)} %` : "keine"}</p>
                <p className="mt-1">
                  {hzFor(Number(editor.width), Number(editor.height)).length > 0
                    ? <span className="text-emerald-300">Vom Treiber angeboten: {hzFor(Number(editor.width), Number(editor.height)).join(", ")} Hz</span>
                    : <span className="text-amber-200">Wird für diesen Bildschirm (noch) nicht angeboten – zuerst im Treiber-Panel als benutzerdefinierte Auflösung anlegen.</span>}
                </p>
              </div>
            )}
            <div className="flex justify-end gap-2 pt-2">
              <Button onClick={() => setEditor(null)}>Abbrechen</Button>
              <Button variant="primary" onClick={saveEditor}>Speichern</Button>
            </div>
          </div>
        )}
      </Modal>

      <Countdown pending={pending} onFinish={finish} />
    </div>
  );
}

function Field({ label, value, onChange, placeholder }: { label: string; value: string; onChange: (v: string) => void; placeholder?: string }) {
  return (
    <label className="block text-xs text-(--color-muted)">{label}
      <input value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm text-white outline-none focus:border-violet-400/40" />
    </label>
  );
}

/** Zeigt, wie die gewählte Auflösung auf dem Monitor erscheint. */
function Preview({ native, sel, scaling }: { native: DisplayMode | null; sel: Selected | null; scaling: ScalingMode }) {
  const nw = native?.width ?? 16;
  const nh = native?.height ?? 9;
  const W = 300;
  const H = (W * nh) / nw;
  let cw = W;
  let ch = H;
  if (sel && scaling !== "stretch") {
    const r = sel.width / sel.height;
    if (scaling === "center") {
      cw = (W * sel.width) / nw;
      ch = (H * sel.height) / nh;
    } else if (r < nw / nh) {
      cw = H * r;
    } else {
      ch = W / r;
    }
  }
  return (
    <div className="flex flex-col items-center">
      <div className="relative grid place-items-center rounded-md border-4 border-zinc-700 bg-black" style={{ width: W, height: H }}>
        {sel && (
          <div className="grid place-items-center rounded-sm bg-linear-to-br from-violet-600/60 to-cyan-500/40 text-xs font-semibold" style={{ width: Math.min(cw, W), height: Math.min(ch, H) }}>
            {sel.width} × {sel.height}
          </div>
        )}
      </div>
      <div className="h-3 w-16 rounded-b bg-zinc-700" />
      <p className="mt-2 text-xs text-(--color-faint)">Monitor nativ {native ? `${native.width} × ${native.height}` : "unbekannt"}</p>
    </div>
  );
}

function Countdown({ pending, onFinish }: { pending: PendingDisplay | null; onFinish: (m: "persist" | "temp" | "revert") => void }) {
  const [left, setLeft] = useState(15);
  const t = useRef<number | undefined>(undefined);
  useEffect(() => {
    if (!pending) return;
    const tick = () => setLeft(Math.max(0, Math.ceil((pending.deadlineMs - Date.now()) / 1000)));
    tick();
    t.current = window.setInterval(tick, 250);
    return () => window.clearInterval(t.current);
  }, [pending]);
  return (
    <Modal open={!!pending} onClose={() => onFinish("revert")} title="Auflösung behalten?">
      {pending && (
        <div className="space-y-4 text-center">
          <p className="text-sm text-(--color-muted)">{pending.width} × {pending.height} @ {pending.hz} Hz auf {pending.device}</p>
          <p className="text-6xl font-black tabular-nums text-gradient">{left}</p>
          <p className="text-xs text-(--color-faint)">Ohne Bestätigung wird automatisch zurückgesetzt.</p>
          <div className="flex flex-col gap-2">
            <Button variant="primary" onClick={() => onFinish("persist")}>Behalten (dauerhaft, im Restore Center rückgängig machbar)</Button>
            <Button onClick={() => onFinish("temp")}>Nur bis zum nächsten Neustart behalten</Button>
            <Button variant="danger" icon={<RotateCcw size={14} />} onClick={() => onFinish("revert")}>Zurücksetzen</Button>
          </div>
        </div>
      )}
    </Modal>
  );
}

function GpuGuide({ vendor }: { vendor: string }) {
  const steps: Record<string, { name: string; link: string | null; scale: string[]; custom: string[] }> = {
    nvidia: {
      name: "NVIDIA", link: "app:nvidia",
      scale: ["NVIDIA-Systemsteuerung öffnen (Rechtsklick auf den Desktop).", "Anzeige → „Desktop-Größe und -Position anpassen“.", "Skalierungsmodus „Vollbild“, „Skalierung durchführen auf: GPU“.", "Haken bei „Von Spielen und Programmen festgelegten Skalierungsmodus außer Kraft setzen“ → Übernehmen."],
      custom: ["Anzeige → „Auflösung ändern“ → „Anpassen…“.", "„Benutzerdefinierte Auflösung erstellen“ → Breite/Höhe/Hz eintragen → Test.", "Danach erscheint die Auflösung hier als „Unterstützt“."],
    },
    amd: {
      name: "AMD", link: "app:amd",
      scale: ["AMD Software: Adrenalin Edition öffnen.", "Zahnrad (Einstellungen) → Anzeige.", "„GPU-Skalierung“ einschalten, „Skalierungsmodus: Vollbild“."],
      custom: ["Anzeige → „Benutzerdefinierte Auflösungen“ → „Neu erstellen“.", "Werte eintragen und speichern – danach hier „Unterstützt“."],
    },
    intel: {
      name: "Intel", link: null,
      scale: ["Intel Graphics Command Center (Microsoft Store) öffnen.", "Anzeige → Skalierung: „Vollbild skalieren“ und „Anwendungseinstellungen überschreiben“."],
      custom: ["Anzeige → „Benutzerdefiniert“ → Auflösung hinzufügen."],
    },
  };
  const s = steps[vendor];
  if (!s) return <p className="text-sm text-(--color-muted)">Für deinen Grafikadapter ist keine Anleitung hinterlegt. Die Windows-Skalierung oben funktioniert trotzdem, sofern der Monitor sie unterstützt.</p>;
  return (
    <div className="space-y-3 text-sm">
      <p className="text-(--color-muted)">Erkannt: <b className="text-white">{s.name}</b>. Viele Treiber übersteuern die Windows-Skalierung – stelle sie einmalig dort auf „Vollbild“:</p>
      <ol className="list-decimal space-y-1 pl-5 text-(--color-muted)">{s.scale.map((x) => <li key={x}>{x}</li>)}</ol>
      <p className="pt-1 text-(--color-muted)"><b className="text-white">Fehlende Auflösung anlegen:</b></p>
      <ol className="list-decimal space-y-1 pl-5 text-(--color-muted)">{s.custom.map((x) => <li key={x}>{x}</li>)}</ol>
      {s.link && <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal(s.link!)}>Offizielle {s.name}-Software</Button>}
    </div>
  );
}
