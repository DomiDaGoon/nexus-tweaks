import { t } from "../lib/i18n";
import { Cpu, ExternalLink, HardDrive, MonitorSmartphone } from "lucide-react";
import type { LiveMetrics } from "../lib/ipc";
import { api } from "../lib/ipc";
import { bytes, mhz, pct } from "../lib/format";
import { useApp } from "../lib/app-context";
import { Button, Card, ErrorNote, InfoNote, Meter, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";

const VENDOR = {
  nvidia: { label: "NVIDIA", color: "green", driver: "driver:nvidia", app: "app:nvidia", appLabel: "NVIDIA App" },
  amd: { label: "AMD", color: "red", driver: "driver:amd", app: "app:amd", appLabel: "AMD Software: Adrenalin" },
  intel: { label: "Intel", color: "cyan", driver: "driver:intel", app: null, appLabel: null },
  other: { label: t("Other"), color: "gray", driver: null, app: null, appLabel: null },
} as const;

const LATENCY_INFO = {
  nvidia: t("NVIDIA Reflex synchronises CPU and GPU so no frames wait in the render queue. Must be enabled in the game. Without Reflex support: “Low Latency Mode” in the NVIDIA Control Panel."),
  amd: t("AMD Anti-Lag (driver, all DX9–12 games) and Anti-Lag 2 (built into the game, e.g. CS2) lower input latency in a GPU limit. Set it in AMD Software: Adrenalin."),
  intel: t("Intel Arc supports XeLL (Xe Low Latency) in selected games with XeSS 2. Set it in the game."),
  other: t("No vendor-specific latency features are known for this graphics adapter."),
} as const;

export function Hardware({ latest }: { latest: LiveMetrics | null }) {
  const { system: info, systemError } = useApp();
  const gpu = latest?.gpu ?? null;
  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="CPU & GPU" subtitle={t("Hardware, drivers and live values. No overclocking, undervolting or voltage changes.")} icon={<Cpu size={20} />} />
      {systemError && <ErrorNote message={systemError} />}
      {!info && <Spinner />}
      {info && (
        <>
          <div className="grid gap-4 lg:grid-cols-2">
            <Card title={t("Processor")} icon={<Cpu size={14} />}>
              <Row label={t("Model")} value={info.cpu.model} />
              <Row label={t("Vendor ID")} value={info.cpu.vendor} />
              <Row label={t("Physical cores")} value={info.cpu.physicalCores?.toString() ?? null} />
              <Row label={t("Logical processors")} value={String(info.cpu.logicalCores)} />
              <Row label={t("Max. clock (firmware)")} value={info.cpu.maxClockMhz ? mhz(info.cpu.maxClockMhz) : null} />
              <Row label={t("Load")} value={latest ? pct(latest.cpuUsage) : null} />
              {latest && latest.cpuPerCore.length > 0 && (
                <div className="mt-3 grid grid-cols-8 gap-1.5" title={t("Load per logical processor")}>
                  {latest.cpuPerCore.map((c, i) => (
                    <div key={i} className="h-10 overflow-hidden rounded bg-white/5">
                      <div className="w-full bg-linear-to-t from-violet-600 to-fuchsia-400 transition-all" style={{ height: `${c}%`, marginTop: `${100 - c}%` }} />
                    </div>
                  ))}
                </div>
              )}
              <Row label={t("RAM total")} value={bytes(info.memory.totalBytes, 0)} />
              <Row label={t("RAM used")} value={latest ? `${bytes(latest.ramUsedBytes)} (${pct(latest.ramUsage)})` : null} />
            </Card>

            {info.gpus.map((g, i) => {
              const v = VENDOR[g.vendor];
              const live = g.vendor === "nvidia" ? gpu : null;
              return (
                <Card key={i} title={`${t("Graphics")} ${info.gpus.length > 1 ? i + 1 : ""}`} icon={<MonitorSmartphone size={14} />} action={<Pill color={v.color}>{v.label}</Pill>}>
                  <Row label={t("Model")} value={g.name} />
                  <Row label={t("Driver version")} value={g.driverVersion} />
                  <Row label={t("Driver date")} value={g.driverDate} />
                  <Row label="VRAM" value={live?.vramTotalBytes ? bytes(live.vramTotalBytes, 0) : g.vramBytes ? bytes(g.vramBytes, 0) : null} reason={g.vramCapped ? t("WMI reports at most 4 GiB; exact value only via nvidia-smi (NVIDIA)") : undefined} />
                  <Row label={t("Resolution / Hz")} value={g.currentResolution ? `${g.currentResolution}${g.refreshRateHz ? ` @ ${g.refreshRateHz} Hz` : ""}` : null} />
                  <Row label={t("Load")} value={live ? pct(live.usage) : null} reason={t(latest?.unavailable.find((u) => u.metric === "gpu")?.reason ?? "") || undefined} />
                  {live && <div className="my-2"><Meter value={live.usage} /></div>}
                  <Row label={t("VRAM used")} value={live ? `${bytes(live.vramUsedBytes)} (${pct(live.vramUsage)})` : null} />
                  <Row label={t("GPU clock")} value={live?.clockMhz ? `${live.clockMhz} MHz` : null} />
                  <Row label={t("Temperature")} value={live?.tempC != null ? `${live.tempC} °C` : null} />
                  <Row label={t("Power draw")} value={live?.powerW != null ? `${live.powerW.toFixed(0)} W` : null} />
                  <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">{LATENCY_INFO[g.vendor]}</p>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {v.driver && <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal(v.driver!)}>{t("Official drivers")}</Button>}
                    {v.app && <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal(v.app!)}>{v.appLabel}</Button>}
                    <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal("settings:graphics")}>{t("Windows graphics settings")}</Button>
                  </div>
                </Card>
              );
            })}
          </div>
          <Card title={t("Motherboard & drives")} icon={<HardDrive size={14} />}>
            <Row label={t("Motherboard")} value={info.mainboard ? [info.mainboard.manufacturer, info.mainboard.product].filter(Boolean).join(" ") || null : null} />
            {info.disks.map((d) => <Row key={d.mountPoint} label={`${d.mountPoint} (${d.kind}, ${d.fileSystem})`} value={t("{a} free of {b}", { a: bytes(d.availableBytes), b: bytes(d.totalBytes, 0) })} />)}
          </Card>
          <InfoNote>{t("Drivers are only offered via the official manufacturer sites. WRATH doesn’t download anything itself.")}</InfoNote>
        </>
      )}
    </div>
  );
}
