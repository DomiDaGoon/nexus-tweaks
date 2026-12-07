import { t } from "../../lib/i18n";
import { useEffect, useState } from "react";
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Crosshair, Keyboard, Monitor, RotateCcw } from "lucide-react";
import { api, type MonitorInfo, type OverlayHotkey } from "../../lib/ipc";
import { vkFromEvent, vkLabel } from "../../lib/keys";
import { renderSvg } from "../../lib/crosshair/render";
import type { Lab } from "../../lib/crosshair/useLab";
import { useLoad } from "../../hooks/useLoad";
import { useFeedback } from "../../components/ui/feedback";
import { Button, Card, InfoNote, Pill, Spinner, Toggle } from "../../components/ui/primitives";
import { Thumb } from "./Library";

const SELECT = "h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white";
const MODS = new Set(["Control", "Shift", "Alt", "Meta"]);

export const hotkeyLabel = (h: OverlayHotkey | null) =>
  h ? [h.ctrl && "Ctrl", h.shift && "Shift", h.alt && "Alt", vkLabel(h.vk)].filter(Boolean).join(" + ") : t("None");

function HotkeyCapture({ value, onChange }: { value: OverlayHotkey | null; onChange: (h: OverlayHotkey | null) => void }) {
  const [listening, setListening] = useState(false);
  useEffect(() => {
    if (!listening) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (MODS.has(e.key)) return;
      if (e.key === "Escape") return setListening(false);
      const vk = vkFromEvent(e);
      if (vk != null) onChange({ ctrl: e.ctrlKey, shift: e.shiftKey, alt: e.altKey, vk });
      setListening(false);
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [listening, onChange]);
  return (
    <div className="flex flex-wrap items-center gap-2">
      <button onClick={() => setListening((l) => !l)}
        className={`h-9 min-w-40 rounded-lg border px-3 font-mono text-sm font-semibold ${listening ? "animate-pulse border-violet-400/60 bg-violet-500/20" : "border-(--color-line-strong) bg-white/[0.04] hover:bg-white/[0.08]"}`}>
        {listening ? t("Press a key combination…") : hotkeyLabel(value)}
      </button>
      {value && <Button size="sm" onClick={() => onChange(null)}>{t("Remove")}</Button>}
    </div>
  );
}

export function OverlayPanel({ lab }: { lab: Lab }) {
  const fb = useFeedback();
  const ov = lab.overlay;
  const monitors = useLoad<MonitorInfo[]>(() => api.overlayMonitors());
  const designs = lab.lib?.designs ?? [];
  const current = designs.find((d) => d.id === ov?.designId) ?? null;

  if (!ov) return <Spinner />;
  const set = (patch: Parameters<Lab["updateOverlay"]>[0]) => void fb.run(() => lab.updateOverlay(patch) as Promise<unknown>);
  const nudge = (dx: number, dy: number) => set({ offsetX: ov.offsetX + dx, offsetY: ov.offsetY + dy });

  return (
    <div className="grid gap-4 lg:grid-cols-2">
      <Card title={t("Desktop overlay")} icon={<Crosshair size={14} />} action={ov.visible ? <Pill color="green">{t("Visible")}</Pill> : <Pill>{t("Hidden")}</Pill>}>
        <div className="flex items-center gap-4">
          {current ? <Thumb d={current} className="h-24 w-24 shrink-0" /> : <div className="grid h-24 w-24 shrink-0 place-items-center rounded-xl border border-dashed border-(--color-line-strong) text-xs text-(--color-faint)">{t("None")}</div>}
          <div className="min-w-0 flex-1 space-y-3">
            <select value={ov.designId ?? ""} onChange={(e) => {
              const d = designs.find((x) => x.id === e.target.value);
              if (d) set({ designId: d.id, svg: renderSvg(d, { uid: "ov" }) });
            }} className={SELECT} aria-label={t("Crosshair")}>
              <option value="" disabled>{t("Choose a crosshair…")}</option>
              {designs.map((d) => <option key={d.id} value={d.id}>{t(d.name)}</option>)}
            </select>
            <label className="flex items-center justify-between text-sm">
              {t("Show overlay")}
              <Toggle checked={ov.visible} disabled={!ov.svg} onChange={(v) => set({ visible: v })} label={t("Show overlay")} />
            </label>
          </div>
        </div>
        <div className="mt-4 space-y-2 text-xs leading-relaxed text-(--color-muted)">
          <p>{t("The overlay is a transparent window on top of everything – clicks go straight through to your game. WRATH doesn’t touch the game itself.")}</p>
        </div>
      </Card>

      <Card title={t("Position & size")} icon={<Monitor size={14} />}>
        <label className="block text-xs text-(--color-muted)">
          {t("Display")}
          <select value={ov.monitor} onChange={(e) => set({ monitor: Number(e.target.value) })} className={`${SELECT} mt-1`}>
            {(monitors.data ?? []).map((m) => <option key={m.index} value={m.index}>{`${m.index + 1}: ${m.name} (${m.width}×${m.height})`}</option>)}
          </select>
        </label>
        <div className="mt-4 flex flex-wrap items-center gap-4">
          <div className="grid grid-cols-3 gap-1">
            <span /><Button size="sm" icon={<ArrowUp size={12} />} onClick={() => nudge(0, -1)} title={t("Up")} /><span />
            <Button size="sm" icon={<ArrowLeft size={12} />} onClick={() => nudge(-1, 0)} title={t("Left")} />
            <Button size="sm" icon={<RotateCcw size={12} />} onClick={() => set({ offsetX: 0, offsetY: 0 })} title={t("Reset position")} />
            <Button size="sm" icon={<ArrowRight size={12} />} onClick={() => nudge(1, 0)} title={t("Right")} />
            <span /><Button size="sm" icon={<ArrowDown size={12} />} onClick={() => nudge(0, 1)} title={t("Down")} /><span />
          </div>
          <p className="text-sm text-(--color-muted)">{t("Offset from screen centre: X {x} px, Y {y} px", { x: ov.offsetX, y: ov.offsetY })}</p>
        </div>
        <label className="mt-4 block text-xs text-(--color-muted)">
          <span className="flex justify-between">{t("Size")}<span>{Math.round(ov.scale * 100)} %</span></span>
          <input type="range" min={25} max={400} step={5} value={Math.round(ov.scale * 100)} onChange={(e) => set({ scale: Number(e.target.value) / 100 })} className="mt-1 w-full accent-violet-500" />
        </label>
      </Card>

      <Card title={t("Hotkey")} icon={<Keyboard size={14} />}>
        <p className="mb-3 text-sm text-(--color-muted)">{t("Show or hide the overlay from anywhere, even in game.")}</p>
        <HotkeyCapture value={ov.hotkey} onChange={(h) => set({ hotkey: h })} />
        <p className="mt-3 text-xs text-(--color-faint)">{t("This combination is reserved while WRATH runs – pick one you don’t use in games. If another program already uses it, it won’t work.")}</p>
      </Card>

      <div className="space-y-3">
        <InfoNote tone="warn">{t("Exclusive fullscreen draws over every window. Set your game to borderless or windowed fullscreen so the overlay stays visible.")}</InfoNote>
        <InfoNote>{t("Custom crosshair overlays are allowed in most games, but some tournaments forbid them. Check the rules of your game or event.")}</InfoNote>
      </div>
    </div>
  );
}
