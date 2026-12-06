import { t } from "../lib/i18n";
import { useEffect, useMemo, useRef, useState } from "react";
import { Activity, ExternalLink, Gamepad2, Layers, RefreshCw } from "lucide-react";
import { api, type LiveMetrics } from "../lib/ipc";
import type { HistoryPoint } from "../hooks/useLiveMetrics";
import { useLoad } from "../hooks/useLoad";
import { pct } from "../lib/format";
import { useApp } from "../lib/app-context";
import { Button, Card, Empty, InfoNote, Meter, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";

interface Verdict { title: string; color: string; text: string }

function avg(v: Array<number | null>): number | null {
  const f = v.filter((x): x is number => x != null);
  return f.length ? f.reduce((a, b) => a + b, 0) / f.length : null;
}

/** Derives the likely bottleneck from real measurements – only as far as the data supports it. */
function analyze(history: HistoryPoint[], coreMax: number[]): Verdict[] {
  const last = history.slice(-15);
  if (last.length < 5) return [];
  const gpu = avg(last.map((h) => h.gpu));
  const vram = avg(last.map((h) => h.vram));
  const ram = avg(last.map((h) => h.ram));
  const cpu = avg(last.map((h) => h.cpu));
  const core = avg(coreMax.slice(-15));
  const out: Verdict[] = [];
  if (vram != null && vram >= 95) out.push({ title: t("VRAM limit"), color: "red", text: t("Video memory is full. Lower texture quality/resolution – otherwise you get streaming stutter.") });
  if (ram != null && ram >= 90) out.push({ title: t("RAM limit"), color: "red", text: t("RAM is almost full; Windows is paging. Close background programs (Process Manager).") });
  if (gpu != null && gpu >= 95) {
    out.push({ title: t("GPU limit"), color: "violet", text: t("The graphics card is fully loaded – that is normal and desirable in games. More FPS only via graphics settings, upscaling (DLSS/FSR/XeSS) or resolution. Reflex/Anti-Lag lowers latency the most here.") });
  } else if (core != null && core >= 90) {
    out.push({ title: t("CPU limit (likely)"), color: "amber", text: t("At least one CPU core runs at ~{c} % while the GPU load is {g}. Reduce background load, use the “High performance” power plan, lower CPU-heavy options (view distance, NPC density, physics).", { c: core.toFixed(0), g: gpu != null ? t("only ~{v} %", { v: gpu.toFixed(0) }) : t("not measurable") }) });
  } else if (gpu != null && gpu < 80 && (core ?? cpu ?? 0) < 80) {
    out.push({ title: t("No hardware limit detected"), color: "cyan", text: t("Neither CPU nor GPU is fully loaded. Typical causes: FPS limit, V-Sync, engine limit, or the game isn’t in the foreground right now.") });
  }
  if (gpu == null) out.push({ title: t("GPU not measurable"), color: "gray", text: t("Without GPU values (currently NVIDIA only) a GPU limit can’t be reliably told apart from other causes.") });
  return out;
}

export function Gaming({ latest, history }: { latest: LiveMetrics | null; history: HistoryPoint[] }) {
  const { navigate } = useApp();
  const coreMax = useRef<number[]>([]);
  const [, force] = useState(0);
  useEffect(() => {
    if (latest && latest.cpuPerCore.length) {
      coreMax.current = [...coreMax.current.slice(-59), Math.max(...latest.cpuPerCore)];
      force((x) => x + 1);
    }
  }, [latest]);
  const verdicts = useMemo(() => analyze(history, coreMax.current), [history]);
  const procs = useLoad(() => api.listProcesses());
  const overlays = (procs.data ?? []).filter((p) => p.overlay);
  const uniqueOverlays = [...new Map(overlays.map((o) => [o.overlay, o])).values()];
  const win = useLoad(() => api.getInputInfo());
  const curCore = coreMax.current.at(-1) ?? null;

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Gaming Optimization" subtitle={t("Start your game, keep WRATH open in the background and come back after 15–30 seconds.")} icon={<Gamepad2 size={20} />} />

      <Card title={t("Live bottleneck analysis")} icon={<Activity size={14} />}>
        <div className="mb-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <MiniMeter label={t("CPU total")} v={latest?.cpuUsage ?? null} />
          <MiniMeter label={t("Busiest CPU core")} v={curCore} />
          <MiniMeter label="GPU" v={latest?.gpu?.usage ?? null} />
          <MiniMeter label="VRAM" v={latest?.gpu?.vramUsage ?? null} />
        </div>
        {verdicts.length === 0 ? <Spinner label={t("Collecting measurements… (at least 5)")} /> : (
          <div className="space-y-2">
            {verdicts.map((v) => (
              <div key={v.title} className="rounded-xl border border-(--color-line) bg-white/[0.02] p-3.5">
                <Pill color={v.color}>{v.title}</Pill>
                <p className="mt-1.5 text-sm text-(--color-muted)">{v.text}</p>
              </div>
            ))}
          </div>
        )}
        <p className="mt-3 text-xs text-(--color-faint)">{t("Based on the average of the last ~15 measurements. FPS themselves are not measured – compare settings with the Benchmark module or your game’s FPS overlay.")}</p>
      </Card>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card title={t("Overlays & recording tools")} icon={<Layers size={14} />} action={<Button size="sm" icon={<RefreshCw size={12} />} onClick={procs.reload}>{t("Scan again")}</Button>}>
          {procs.loading && !procs.data ? <Spinner /> : uniqueOverlays.length === 0 ? <Empty>{t("No known overlays active.")}</Empty> : (
            <ul className="space-y-2">
              {uniqueOverlays.map((o) => (
                <li key={o.pid} className="flex items-center justify-between gap-3 text-sm">
                  <span>{t(o.overlay ?? "")}</span>
                  <span className="text-xs text-(--color-faint)">{o.name} · {o.cpu.toFixed(1)} % CPU</span>
                </li>
              ))}
            </ul>
          )}
          <p className="mt-3 text-xs text-(--color-faint)">{t("Overlays hook into the image output. Usually a small effect, but a cause of stutter or anti-cheat conflicts – turn them off in the app if you don’t need them.")}</p>
          <Button size="sm" className="mt-3" onClick={() => navigate("process")}>{t("Go to Process Manager")}</Button>
        </Card>

        <Card title={t("Windows gaming settings")}>
          {!win.data ? <Spinner /> : (
            <>
              <Row label={t("Game Mode")} value={win.data.gameMode == null ? null : win.data.gameMode ? t("On") : t("Off")} action={<Link target="settings:gamemode" />} />
              <Row label={t("Hardware-accel. GPU scheduling")} value={win.data.hagsMode == null ? t("Windows default") : win.data.hagsMode === 2 ? t("On") : t("Off")} action={<Link target="settings:graphics" />} />
              <Row label={t("Optimizations for windowed games")} value={win.data.windowedOptimizations == null ? t("Windows default") : win.data.windowedOptimizations ? t("On") : t("Off")} action={<Link target="settings:graphics" />} />
              <Row label={t("Variable refresh rate (VRR)")} value={win.data.vrrOptimize == null ? t("Windows default") : win.data.vrrOptimize ? t("On") : t("Off")} action={<Link target="settings:graphics" />} />
              <Row label="Xbox Game Bar" value={t("Settings")} action={<Link target="settings:gamebar" />} />
              <Button size="sm" className="mt-3" onClick={() => navigate("windows")}>{t("Apply gaming tweaks")}</Button>
            </>
          )}
        </Card>
      </div>

      <div className="grid gap-4 lg:grid-cols-3">
        <Card title={t("Frame limit")}>
          <p className="text-sm leading-relaxed text-(--color-muted)">
            {t("An FPS limit just below your stable frame rate gives even frame times and lowers latency in a GPU limit, because frames don’t pile up in the queue. With G-SYNC/FreeSync: limit 3–4 FPS below the monitor refresh rate so VRR stays active. The in-game limit is usually better than the driver one.")}
          </p>
        </Card>
        <Card title="V-Sync">
          <p className="text-sm leading-relaxed text-(--color-muted)">
            {t("V-Sync prevents tearing but adds latency – especially when FPS are above the monitor refresh rate. Competitive: V-Sync off. With a VRR monitor: V-Sync on in the driver + an FPS limit just below is a proven combination for a tear-free image with low latency.")}
          </p>
        </Card>
        <Card title="Reflex & Anti-Lag">
          <p className="text-sm leading-relaxed text-(--color-muted)">
            {t("NVIDIA Reflex and AMD Anti-Lag 2 must be supported by the game and help most in a GPU limit. Which of your games support them is shown under")} <button className="text-violet-300 underline" onClick={() => navigate("profiles")}>Game Profiles</button>.
          </p>
        </Card>
      </div>
      <InfoNote tone="warn">{t("No setting guarantees more FPS. Check every change with the same game scene before and after.")}</InfoNote>
    </div>
  );
}

function MiniMeter({ label, v }: { label: string; v: number | null }) {
  return (
    <div>
      <div className="mb-1 flex justify-between text-xs"><span className="text-(--color-muted)">{label}</span><span className="tabular-nums">{pct(v)}</span></div>
      <Meter value={v} accent={v != null && v >= 90 ? "red" : "violet"} />
    </div>
  );
}

export function Link({ target }: { target: string }) {
  return (
    <button onClick={() => api.openExternal(target)} className="text-(--color-faint) hover:text-violet-300" title={t("Open")}>
      <ExternalLink size={13} />
    </button>
  );
}
