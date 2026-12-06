import { t } from "../lib/i18n";
import { useState, type ReactNode } from "react";
import { Activity, CheckCircle2, Cpu, Gauge, HardDrive, MemoryStick, MonitorSmartphone, Network, Thermometer, Zap } from "lucide-react";
import { api, type Analysis, type LiveMetrics, type ProfileReport } from "../lib/ipc";
import type { HistoryPoint } from "../hooks/useLiveMetrics";
import { bytes, duration, mhz, NA, orNA, pct, rate } from "../lib/format";
import { BENEFIT, useApp } from "../lib/app-context";
import type { ModuleId } from "../lib/modules";
import { Button, Card, ErrorNote, InfoNote, Meter, Pill, Row, Skeleton, Spinner, Value } from "../components/ui/primitives";
import { Modal, useFeedback } from "../components/ui/feedback";
import { LiveChart } from "../components/ui/LiveChart";
import { useLoad } from "../hooks/useLoad";

export function Dashboard({ latest, history, liveError }: { latest: LiveMetrics | null; history: HistoryPoint[]; liveError: string | null }) {
  const { system: info, systemError, settings } = useApp();
  const [optimizeOpen, setOptimizeOpen] = useState(false);
  const reason = (metric: string) => latest?.unavailable.find((u) => u.metric === metric)?.reason;
  const gpu = latest?.gpu ?? null;
  const lat = useLatencyPoll(settings?.latencyHost ?? "1.1.1.1", settings?.latencyPort ?? 443);

  return (
    <div className="mx-auto grid max-w-[1600px] grid-cols-12 gap-4">
      {(systemError || liveError) && (
        <div className="col-span-12">
          <ErrorNote message={systemError ?? liveError ?? ""} />
        </div>
      )}

      <section className="glass relative col-span-12 overflow-hidden p-6">
        <div className="pointer-events-none absolute -top-24 -right-24 h-64 w-64 rounded-full bg-violet-500/20 blur-3xl" />
        <div className="pointer-events-none absolute -bottom-24 left-1/3 h-48 w-48 rounded-full bg-cyan-400/10 blur-3xl" />
        <div className="relative flex flex-wrap items-center justify-between gap-6">
          <div>
            <p className="text-xs tracking-[0.25em] text-(--color-muted) uppercase">{t("System overview")}</p>
            <h1 className="mt-1 text-2xl font-bold">{info ? orNA(info.os.hostname) : <Skeleton className="h-7 w-48" />}</h1>
            <p className="mt-1 text-sm text-(--color-muted)">{info ? `${orNA(info.os.longVersion)} · ${t("Uptime")} ${duration(info.os.uptimeSecs)}` : " "}</p>
          </div>
          <Button variant="primary" size="lg" icon={<Zap size={16} />} onClick={() => setOptimizeOpen(true)}>
            OPTIMIZE MY PC
          </Button>
        </div>
      </section>

      <Stat className="col-span-12 sm:col-span-6 xl:col-span-3" icon={<Cpu size={16} />} label="CPU"
        value={latest ? pct(latest.cpuUsage) : null} meter={latest?.cpuUsage ?? null}
        sub={latest ? t("Reported clock: {v}", { v: mhz(latest.cpuReportedMhz) }) : undefined} />
      <Stat className="col-span-12 sm:col-span-6 xl:col-span-3" icon={<MemoryStick size={16} />} label="RAM" accent="cyan"
        value={latest ? pct(latest.ramUsage) : null} meter={latest?.ramUsage ?? null}
        sub={latest ? `${bytes(latest.ramUsedBytes)} / ${bytes(latest.ramTotalBytes)}` : undefined} />
      <Stat className="col-span-12 sm:col-span-6 xl:col-span-3" icon={<MonitorSmartphone size={16} />} label="GPU"
        value={latest ? (gpu ? pct(gpu.usage) : NA) : null} meter={gpu?.usage ?? null} reason={reason("gpu")}
        sub={gpu ? `VRAM ${bytes(gpu.vramUsedBytes)} / ${bytes(gpu.vramTotalBytes)} · ${gpu.clockMhz ? `${gpu.clockMhz} MHz` : NA}` : `VRAM: ${NA}`} />
      <Stat className="col-span-12 sm:col-span-6 xl:col-span-3" icon={<Network size={16} />} label={`${t("Latency")} · ${settings?.latencyHost ?? ""}`} accent="cyan"
        value={lat.data ? (lat.data.avgMs != null ? `${lat.data.avgMs.toFixed(0)} ms` : NA) : null}
        meter={null}
        sub={lat.data ? `Jitter ${lat.data.jitterMs != null ? lat.data.jitterMs.toFixed(1) + " ms" : NA} · ${t("Loss")} ${lat.data.lossPercent.toFixed(0)} % · ↓ ${rate(latest?.netRxBytesPerSec)} ↑ ${rate(latest?.netTxBytesPerSec)}` : (lat.error ? t(lat.error) : undefined)} />

      <Card className="col-span-12 xl:col-span-6" title="CPU · GPU · RAM" icon={<Activity size={14} />}>
        <LiveChart data={history} max={100} unit=" %"
          series={[{ key: "cpu", label: "CPU", color: "#a855f7" }, { key: "gpu", label: "GPU", color: "#f472b6" }, { key: "ram", label: "RAM", color: "#22d3ee" }]} />
      </Card>
      <Card className="col-span-12 xl:col-span-6" title={t("Network throughput")} icon={<Network size={14} />}>
        <LiveChart data={history} format={(v) => rate(v)}
          series={[{ key: "rx", label: "Download", color: "#22d3ee" }, { key: "tx", label: "Upload", color: "#a855f7" }]} />
      </Card>

      <Card className="col-span-12 lg:col-span-6 xl:col-span-4" title="Hardware" icon={<Cpu size={14} />}>
        {info ? (
          <>
            <Row label="CPU" value={info.cpu.model} />
            <Row label={t("Cores / threads")} value={`${info.cpu.physicalCores ?? "?"} / ${info.cpu.logicalCores}`} />
            {info.gpus.length === 0 && <Row label="GPU" value={null} />}
            {info.gpus.map((g, i) => <Row key={i} label={info.gpus.length > 1 ? `GPU ${i + 1}` : "GPU"} value={g.name} />)}
            <Row label="RAM" value={bytes(info.memory.totalBytes, 0)} />
            <Row label={t("Motherboard")} value={info.mainboard ? [info.mainboard.manufacturer, info.mainboard.product].filter(Boolean).join(" ") || null : null} />
            <Row label="Windows" value={info.os.longVersion} />
          </>
        ) : <Spinner />}
      </Card>

      <Card className="col-span-12 lg:col-span-6 xl:col-span-4" title={t("Drives")} icon={<HardDrive size={14} />}>
        {info ? (
          <ul className="space-y-4">
            {info.disks.map((d) => {
              const p = d.totalBytes > 0 ? ((d.totalBytes - d.availableBytes) / d.totalBytes) * 100 : null;
              return (
                <li key={d.mountPoint}>
                  <div className="mb-1.5 flex justify-between text-sm">
                    <span className="font-medium">{d.mountPoint} <span className="text-xs text-(--color-faint)">{d.kind} · {d.fileSystem}</span></span>
                    <span className="text-(--color-muted)">{t("{a} free of {b}", { a: bytes(d.availableBytes), b: bytes(d.totalBytes, 0) })}</span>
                  </div>
                  <Meter value={p} accent={p != null && p > 90 ? "red" : "cyan"} />
                </li>
              );
            })}
          </ul>
        ) : <Spinner />}
      </Card>

      <Card className="col-span-12 xl:col-span-4" title={t("Sensors")} icon={<Thermometer size={14} />}>
        <Row label={t("GPU temperature")} value={gpu?.tempC != null ? `${gpu.tempC.toFixed(0)} °C` : null} reason={reason("gpu")} />
        <Row label={t("GPU power draw")} value={gpu?.powerW != null ? `${gpu.powerW.toFixed(0)} W` : null} reason={reason("gpu")} />
        <Row label={t("GPU memory clock")} value={gpu?.memClockMhz != null ? `${gpu.memClockMhz} MHz` : null} reason={reason("gpu")} />
        <Row label={t("CPU temperature")} value={null} reason={reason("cpuTemp")} />
        <p className="mt-3 text-xs leading-relaxed text-(--color-faint)">{t("Unavailable values are never estimated – hover for the reason.")}</p>
      </Card>

      <OptimizeModal open={optimizeOpen} onClose={() => setOptimizeOpen(false)} />
    </div>
  );
}

function useLatencyPoll(host: string, port: number) {
  // Light measurement when opened and on request – no constant polling.
  return useLoad(() => api.measureLatency(host, port, 4), [host, port]);
}

function Stat({ icon, label, value, sub, meter, accent = "violet", reason, className }: {
  icon: ReactNode; label: string; value: string | null; sub?: string; meter: number | null; accent?: "violet" | "cyan"; reason?: string; className?: string;
}) {
  return (
    <Card className={className}>
      <div className="mb-3 flex items-center gap-2 text-xs tracking-wider text-(--color-muted) uppercase">
        <span className={accent === "violet" ? "text-violet-300" : "text-cyan-300"}>{icon}</span>
        <span className="truncate">{label}</span>
      </div>
      <div className="mb-3 text-3xl font-bold tabular-nums">{value === null ? <Skeleton className="h-9 w-24" /> : <Value value={value} reason={reason ? t(reason) : undefined} />}</div>
      <Meter value={meter} accent={accent} />
      {sub && <p className="mt-2 truncate text-xs text-(--color-faint)" title={sub}>{sub}</p>}
    </Card>
  );
}

/* ── OPTIMIZE MY PC ──────────────────────────────────────────────── */

const PRIO: Record<string, { label: string; color: string }> = {
  high: { label: t("High"), color: "red" },
  medium: { label: t("Medium"), color: "amber" },
  low: { label: t("Low"), color: "cyan" },
  info: { label: "Info", color: "gray" },
};

function OptimizeModal({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { navigate } = useApp();
  const fb = useFeedback();
  const [phase, setPhase] = useState<"idle" | "analyzing" | "results" | "applying" | "done">("idle");
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [report, setReport] = useState<ProfileReport | null>(null);

  const start = async () => {
    setPhase("analyzing");
    const a = await fb.run(() => api.analyzeSystem());
    if (!a) return setPhase("idle");
    setAnalysis(a);
    setSelected(new Set(a.recommendations.filter((r) => r.action && !r.action.startsWith("navigate:") && r.priority !== "low").map((r) => r.action!)));
    setPhase("results");
  };

  const apply = async () => {
    const actions = [...selected];
    const ok = await fb.confirm({
      title: t("Apply {n} changes?", { n: actions.length }),
      body: t("The current value is backed up before every change. Everything can be undone individually or together in the Restore Center."),
      confirmLabel: t("Apply"),
    });
    if (!ok) return;
    setPhase("applying");
    const r = await fb.run(() => api.applyRecommendations(actions));
    if (!r) return setPhase("results");
    setReport(r);
    setPhase("done");
  };

  const close = () => {
    onClose();
    window.setTimeout(() => setPhase("idle"), 300);
  };

  const go = (target: string) => {
    close();
    navigate(target.replace("navigate:", "") as ModuleId);
  };

  return (
    <Modal open={open} onClose={close} title="OPTIMIZE MY PC" wide>
      {phase === "idle" && (
        <div className="space-y-4">
          <p className="text-sm text-(--color-muted)">
            {t("WRATH analyses hardware, Windows and gaming settings, power plan, background load, startup apps, storage and drivers. Then you see every recommendation with its reason, benefit and downsides – and decide yourself.")}
          </p>
          <InfoNote>{t("The analysis changes nothing. There are no guaranteed FPS gains – measure before and after in the Benchmark module.")}</InfoNote>
          <Button variant="primary" icon={<Gauge size={16} />} onClick={start}>{t("Start analysis")}</Button>
        </div>
      )}
      {phase === "analyzing" && <Spinner label={t("Analysing system… (about 3–5 seconds)")} />}
      {(phase === "results" || phase === "applying") && analysis && (
        <div className="space-y-5">
          <div className="grid gap-2 sm:grid-cols-2">
            {analysis.steps.map(([s, d]) => (
              <div key={s} className="flex items-start gap-2 text-sm">
                <CheckCircle2 size={16} className="mt-0.5 shrink-0 text-emerald-400" />
                <span><span className="text-white">{t(s)}</span> <span className="text-(--color-faint)">· {t(d)}</span></span>
              </div>
            ))}
          </div>
          <ul className="space-y-2.5">
            {analysis.recommendations.map((r) => {
              const actionable = !!r.action && !r.action.startsWith("navigate:");
              const checked = actionable && selected.has(r.action!);
              return (
                <li key={r.id} className={`rounded-xl border p-4 ${r.kind === "not_recommended" ? "border-red-400/15 bg-red-400/[0.03]" : "border-(--color-line) bg-white/[0.02]"}`}>
                  <div className="flex items-start gap-3">
                    {actionable ? (
                      <input type="checkbox" checked={checked} className="mt-1 h-4 w-4 accent-violet-500"
                        onChange={() => setSelected((s) => { const n = new Set(s); n.has(r.action!) ? n.delete(r.action!) : n.add(r.action!); return n; })} />
                    ) : <span className="w-4" />}
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="font-semibold">{t(r.title)}</span>
                        <Pill color={PRIO[r.priority]?.color}>{PRIO[r.priority]?.label}</Pill>
                        <Pill color={BENEFIT[r.kind]?.color}>{BENEFIT[r.kind]?.label}</Pill>
                        {r.reversible && r.kind !== "not_recommended" && <Pill color="green">{t("Reversible")}</Pill>}
                      </div>
                      <p className="mt-1 text-sm text-(--color-muted)">{t(r.description)}</p>
                      <div className="mt-2 grid gap-1 text-xs text-(--color-faint) md:grid-cols-3">
                        <span><b className="text-(--color-muted)">{t("Reason:")}</b> {t(r.reason)}</span>
                        <span><b className="text-(--color-muted)">{t("Expected:")}</b> {t(r.expected)}</span>
                        <span><b className="text-(--color-muted)">{t("Downsides:")}</b> {t(r.downside)}</span>
                      </div>
                    </div>
                    {r.action?.startsWith("navigate:") && <Button size="sm" onClick={() => go(r.action!)}>{t("Open")}</Button>}
                  </div>
                </li>
              );
            })}
          </ul>
          <div className="sticky bottom-0 flex items-center justify-between gap-3 border-t border-(--color-line) bg-(--color-surface-2) pt-4">
            <span className="text-sm text-(--color-muted)">{t("{n} selected", { n: selected.size })}</span>
            <Button variant="primary" busy={phase === "applying"} disabled={selected.size === 0} onClick={apply}>{t("Apply selected")}</Button>
          </div>
        </div>
      )}
      {phase === "done" && report && (
        <div className="space-y-4">
          <p className="text-lg font-semibold text-emerald-300">{t("{n} changes applied", { n: report.applied.length })}</p>
          <ReportView report={report} />
          <div className="flex gap-2">
            <Button variant="primary" onClick={() => go("navigate:benchmark")}>{t("Measure now")}</Button>
            <Button onClick={() => go("navigate:restore")}>{t("View in Restore Center")}</Button>
          </div>
        </div>
      )}
    </Modal>
  );
}

export function ReportView({ report }: { report: ProfileReport }) {
  return (
    <div className="space-y-2 text-sm">
      {report.applied.length > 0 && <p><b className="text-emerald-300">{t("Applied:")}</b> {report.applied.map((x) => t(x)).join(", ")}</p>}
      {report.unchanged.length > 0 && <p className="text-(--color-muted)"><b>{t("Already set:")}</b> {report.unchanged.map((x) => t(x)).join(", ")}</p>}
      {report.failed.map(([n, e]) => <p key={n} className="text-red-300"><b>{t(n)}:</b> {t(e)}</p>)}
      {report.notes.map((n) => <p key={n} className="text-amber-200/90">{t(n)}</p>)}
    </div>
  );
}
