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
  other: { label: "Sonstige", color: "gray", driver: null, app: null, appLabel: null },
} as const;

const LATENCY_INFO = {
  nvidia: "NVIDIA Reflex synchronisiert CPU und GPU, damit keine Bilder in der Render-Warteschlange warten. Muss im Spiel aktiviert werden. Ohne Reflex-Unterstützung: „Modus für niedrige Latenz“ in der NVIDIA-Systemsteuerung.",
  amd: "AMD Anti-Lag (Treiber, alle DX9–12-Spiele) und Anti-Lag 2 (im Spiel integriert, z. B. CS2) senken die Eingabelatenz im GPU-Limit. Einstellbar in AMD Software: Adrenalin.",
  intel: "Intel Arc unterstützt XeLL (Xe Low Latency) in ausgewählten Spielen mit XeSS 2. Einstellung im Spiel.",
  other: "Für diesen Grafikadapter sind keine herstellerspezifischen Latenzfunktionen bekannt.",
} as const;

export function Hardware({ latest }: { latest: LiveMetrics | null }) {
  const { system: info, systemError } = useApp();
  const gpu = latest?.gpu ?? null;
  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="CPU & GPU" subtitle="Hardware, Treiber und Live-Werte. Kein Übertakten, Undervolting oder Spannungsänderungen." icon={<Cpu size={20} />} />
      {systemError && <ErrorNote message={systemError} />}
      {!info && <Spinner />}
      {info && (
        <>
          <div className="grid gap-4 lg:grid-cols-2">
            <Card title="Prozessor" icon={<Cpu size={14} />}>
              <Row label="Modell" value={info.cpu.model} />
              <Row label="Hersteller-ID" value={info.cpu.vendor} />
              <Row label="Physische Kerne" value={info.cpu.physicalCores?.toString() ?? null} />
              <Row label="Logische Prozessoren" value={String(info.cpu.logicalCores)} />
              <Row label="Max. Takt (Firmware)" value={info.cpu.maxClockMhz ? mhz(info.cpu.maxClockMhz) : null} />
              <Row label="Auslastung" value={latest ? pct(latest.cpuUsage) : null} />
              {latest && latest.cpuPerCore.length > 0 && (
                <div className="mt-3 grid grid-cols-8 gap-1.5" title="Auslastung pro logischem Prozessor">
                  {latest.cpuPerCore.map((c, i) => (
                    <div key={i} className="h-10 overflow-hidden rounded bg-white/5">
                      <div className="w-full bg-linear-to-t from-violet-600 to-fuchsia-400 transition-all" style={{ height: `${c}%`, marginTop: `${100 - c}%` }} />
                    </div>
                  ))}
                </div>
              )}
              <Row label="RAM gesamt" value={bytes(info.memory.totalBytes, 0)} />
              <Row label="RAM belegt" value={latest ? `${bytes(latest.ramUsedBytes)} (${pct(latest.ramUsage)})` : null} />
            </Card>

            {info.gpus.map((g, i) => {
              const v = VENDOR[g.vendor];
              const live = g.vendor === "nvidia" ? gpu : null;
              return (
                <Card key={i} title={`Grafik ${info.gpus.length > 1 ? i + 1 : ""}`} icon={<MonitorSmartphone size={14} />} action={<Pill color={v.color}>{v.label}</Pill>}>
                  <Row label="Modell" value={g.name} />
                  <Row label="Treiberversion" value={g.driverVersion} />
                  <Row label="Treiberdatum" value={g.driverDate} />
                  <Row label="VRAM" value={live?.vramTotalBytes ? bytes(live.vramTotalBytes, 0) : g.vramBytes ? bytes(g.vramBytes, 0) : null} reason={g.vramCapped ? "WMI meldet maximal 4 GiB; exakter Wert nur über nvidia-smi (NVIDIA)" : undefined} />
                  <Row label="Auflösung / Hz" value={g.currentResolution ? `${g.currentResolution}${g.refreshRateHz ? ` @ ${g.refreshRateHz} Hz` : ""}` : null} />
                  <Row label="Auslastung" value={live ? pct(live.usage) : null} reason={latest?.unavailable.find((u) => u.metric === "gpu")?.reason} />
                  {live && <div className="my-2"><Meter value={live.usage} /></div>}
                  <Row label="VRAM belegt" value={live ? `${bytes(live.vramUsedBytes)} (${pct(live.vramUsage)})` : null} />
                  <Row label="GPU-Takt" value={live?.clockMhz ? `${live.clockMhz} MHz` : null} />
                  <Row label="Temperatur" value={live?.tempC != null ? `${live.tempC} °C` : null} />
                  <Row label="Leistungsaufnahme" value={live?.powerW != null ? `${live.powerW.toFixed(0)} W` : null} />
                  <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">{LATENCY_INFO[g.vendor]}</p>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {v.driver && <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal(v.driver!)}>Offizielle Treiber</Button>}
                    {v.app && <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal(v.app!)}>{v.appLabel}</Button>}
                    <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal("settings:graphics")}>Windows-Grafikeinstellungen</Button>
                  </div>
                </Card>
              );
            })}
          </div>
          <Card title="Mainboard & Laufwerke" icon={<HardDrive size={14} />}>
            <Row label="Mainboard" value={info.mainboard ? [info.mainboard.manufacturer, info.mainboard.product].filter(Boolean).join(" ") || null : null} />
            {info.disks.map((d) => <Row key={d.mountPoint} label={`${d.mountPoint} (${d.kind}, ${d.fileSystem})`} value={`${bytes(d.availableBytes)} frei von ${bytes(d.totalBytes, 0)}`} />)}
          </Card>
          <InfoNote>Treiber werden nur über die offiziellen Herstellerseiten angeboten. WRATH lädt selbst nichts herunter.</InfoNote>
        </>
      )}
    </div>
  );
}
