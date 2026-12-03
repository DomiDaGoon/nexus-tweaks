import { useState } from "react";
import { Globe, Network, Radar, RefreshCw, Wifi } from "lucide-react";
import { api, type DnsBench, type LatencyResult } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const KIND: Record<string, string> = { ethernet: "Ethernet (LAN)", wlan: "WLAN", virtual: "Virtuell/VPN", bluetooth: "Bluetooth", unknown: "Unbekannt" };
const PRESETS = [
  { id: "cloudflare", label: "Cloudflare", ips: "1.1.1.1 · 1.0.0.1" },
  { id: "google", label: "Google", ips: "8.8.8.8 · 8.8.4.4" },
  { id: "quad9", label: "Quad9", ips: "9.9.9.9 · 149.112.112.112" },
  { id: "automatic", label: "Automatisch (DHCP)", ips: "vom Router" },
];
const TARGETS = [
  { host: "1.1.1.1", port: 443, label: "Cloudflare" },
  { host: "8.8.8.8", port: 443, label: "Google" },
  { host: "9.9.9.9", port: 443, label: "Quad9" },
];

const ms = (v: number | null) => (v == null ? "–" : `${v.toFixed(1)} ms`);

export function NetworkPage() {
  const { settings } = useApp();
  const fb = useFeedback();
  const adapters = useLoad(() => api.listAdapters());
  const [lat, setLat] = useState<LatencyResult[]>([]);
  const [latBusy, setLatBusy] = useState(false);
  const [host, setHost] = useState(settings?.latencyHost ?? "1.1.1.1");
  const [port, setPort] = useState(settings?.latencyPort ?? 443);
  const [dns, setDns] = useState<DnsBench[] | null>(null);
  const [dnsBusy, setDnsBusy] = useState(false);
  const [custom, setCustom] = useState({ primary: "", secondary: "" });
  const [busy, setBusy] = useState<string | null>(null);

  const testLatency = async (targets: Array<{ host: string; port: number }>) => {
    setLatBusy(true);
    const out: LatencyResult[] = [];
    for (const t of targets) {
      const r = await fb.run(() => api.measureLatency(t.host, t.port, 10));
      if (r) out.push(r);
    }
    setLat(out);
    setLatBusy(false);
  };
  const benchDns = async () => {
    setDnsBusy(true);
    const r = await fb.run(() => api.dnsBenchmark(custom.primary || undefined));
    if (r) setDns(r);
    setDnsBusy(false);
  };
  const applyDns = async (adapter: string, profile: string, label: string) => {
    const ok = await fb.confirm({
      title: `DNS für „${adapter}“ auf ${label} setzen?`,
      body: <>Die aktuelle DNS-Konfiguration wird gesichert und ist im Restore Center wiederherstellbar. Windows fragt per UAC nach Adminrechten. Die Verbindung kann kurz unterbrochen werden.<br /><br /><b>Hinweis:</b> DNS beeinflusst nur, wie schnell Namen aufgelöst werden – nicht den Ping während eines Spiels.</>,
      confirmLabel: "DNS ändern",
    });
    if (!ok) return;
    setBusy(adapter + profile);
    const r = await fb.run(() => api.setDns(adapter, profile, custom.primary, custom.secondary), `DNS für „${adapter}“ geändert.`);
    if (r) adapters.set(r);
    setBusy(null);
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Network" subtitle="Verbindung messen und DNS sauber konfigurieren – ohne riskante TCP-Registry-Tweaks." icon={<Network size={20} />}
        action={<Button icon={<RefreshCw size={14} />} busy={busy === "flush"} onClick={async () => { setBusy("flush"); await fb.run(() => api.flushDns(), "DNS-Cache geleert."); setBusy(null); }}>DNS-Cache leeren</Button>} />

      <Card title="Netzwerkadapter" icon={<Wifi size={14} />}>
        {adapters.error && <ErrorNote message={adapters.error} />}
        {adapters.loading && !adapters.data && <Spinner />}
        {adapters.data?.length === 0 && <Empty>Kein aktiver IPv4-Adapter gefunden.</Empty>}
        <div className="grid gap-4 lg:grid-cols-2">
          {adapters.data?.map((a) => (
            <div key={a.guid} className="rounded-xl border border-(--color-line) p-4">
              <div className="mb-2 flex items-center justify-between"><span className="font-semibold">{a.name}</span><Pill color={a.kind === "ethernet" ? "green" : a.kind === "wlan" ? "amber" : "gray"}>{KIND[a.kind]}</Pill></div>
              <Row label="IPv4" value={a.ipv4.join(", ")} />
              <Row label="Adresse per" value={a.dhcp ? "DHCP" : "Statisch"} />
              <Row label="DNS" value={a.dnsStatic.length ? `${a.dnsStatic.join(", ")} (manuell)` : a.dnsDhcp.length ? `${a.dnsDhcp.join(", ")} (automatisch)` : null} />
              <p className="mt-3 mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">DNS-Profil</p>
              <div className="flex flex-wrap gap-2">
                {PRESETS.map((p) => <Button key={p.id} size="sm" busy={busy === a.name + p.id} onClick={() => applyDns(a.name, p.id, p.label)} title={p.ips}>{p.label}</Button>)}
                <Button size="sm" disabled={!custom.primary} busy={busy === a.name + "custom"} onClick={() => applyDns(a.name, "custom", `${custom.primary} ${custom.secondary}`)}>Custom DNS</Button>
              </div>
              {a.kind === "wlan" && <p className="mt-3 text-xs text-amber-200/80">WLAN hat typischerweise mehr Jitter und Paketverlust als ein Kabel. Für kompetitives Spielen ist LAN die wirksamste Netzwerkoptimierung.</p>}
            </div>
          ))}
        </div>
        <div className="mt-4 flex flex-wrap items-center gap-2 text-sm">
          <span className="text-(--color-muted)">Custom DNS:</span>
          <input value={custom.primary} onChange={(e) => setCustom({ ...custom, primary: e.target.value })} placeholder="Primär (IPv4)" className="h-8 w-36 rounded-lg border border-(--color-line) bg-black/30 px-2 font-mono text-xs outline-none" />
          <input value={custom.secondary} onChange={(e) => setCustom({ ...custom, secondary: e.target.value })} placeholder="Sekundär (optional)" className="h-8 w-36 rounded-lg border border-(--color-line) bg-black/30 px-2 font-mono text-xs outline-none" />
        </div>
      </Card>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card title="Latenz, Jitter & Paketverlust" icon={<Radar size={14} />}>
          <div className="mb-3 flex flex-wrap gap-2">
            <input value={host} onChange={(e) => setHost(e.target.value)} className="h-9 min-w-0 flex-1 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none" placeholder="Host oder IP" />
            <input type="number" value={port} onChange={(e) => setPort(Number(e.target.value))} className="h-9 w-20 rounded-lg border border-(--color-line) bg-black/30 px-2 text-sm outline-none" />
            <Button variant="primary" busy={latBusy} onClick={() => testLatency([{ host, port }])}>Testen</Button>
            <Button busy={latBusy} onClick={() => testLatency(TARGETS)}>3 Server vergleichen</Button>
          </div>
          {lat.length === 0 ? <p className="text-sm text-(--color-faint)">10 Messungen pro Ziel über TCP-Verbindungsaufbau.</p> : (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">Ziel</th><th>Ø</th><th>Min/Max</th><th>Jitter</th><th>Verlust</th></tr></thead>
              <tbody>
                {lat.map((r) => (
                  <tr key={r.host + r.port} className="border-t border-(--color-line)">
                    <td className="py-2">{r.host}<span className="block text-xs text-(--color-faint)">{r.address}:{r.port}</span></td>
                    <td className="font-semibold tabular-nums">{ms(r.avgMs)}</td>
                    <td className="tabular-nums text-(--color-muted)">{ms(r.minMs)} / {ms(r.maxMs)}</td>
                    <td className="tabular-nums">{ms(r.jitterMs)}</td>
                    <td className={r.lossPercent > 0 ? "text-red-300" : "text-emerald-300"}>{r.lossPercent.toFixed(0)} %</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <p className="mt-3 text-xs text-(--color-faint)">Gemessen wird die Zeit für den TCP-Handshake – ein realistischer Wert für den Netzweg. Der Ping im Spiel hängt zusätzlich vom Spielserver und dessen Standort ab.</p>
        </Card>

        <Card title="DNS-Benchmark" icon={<Globe size={14} />} action={<Button size="sm" variant="primary" busy={dnsBusy} onClick={benchDns}>Messen</Button>}>
          {dnsBusy && <Spinner label="Frage 10 Domains bei jedem Server direkt ab…" />}
          {!dnsBusy && !dns && <p className="text-sm text-(--color-faint)">Misst die reine Auflösungszeit direkt beim jeweiligen DNS-Server (ohne Windows-Cache). Ein eingetragener Custom DNS wird mitgemessen.</p>}
          {!dnsBusy && dns && (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">Server</th><th>Ø</th><th>Min/Max</th><th>Antworten</th></tr></thead>
              <tbody>
                {[...dns].sort((a, b) => (a.avgMs ?? 1e9) - (b.avgMs ?? 1e9)).map((d, i) => (
                  <tr key={d.server} className="border-t border-(--color-line)">
                    <td className="py-2">{d.label} {i === 0 && d.avgMs != null && <Pill color="green">Schnellster</Pill>}<span className="block font-mono text-xs text-(--color-faint)">{d.server}</span></td>
                    <td className="font-semibold tabular-nums">{ms(d.avgMs)}</td>
                    <td className="tabular-nums text-(--color-muted)">{ms(d.minMs)} / {ms(d.maxMs)}</td>
                    <td>{d.answered}/{d.queries}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </Card>
      </div>

      <InfoNote>
        <b>DNS-Zeit ≠ Gaming-Ping.</b> Der DNS-Server wird nur beim Verbindungsaufbau gefragt, welche IP ein Server hat. Danach läuft der Spielverkehr direkt –
        ein schnellerer DNS senkt den Ping während des Spielens nicht. Er kann Ladezeiten von Webseiten/Launchern minimal verbessern und Zuverlässigkeit oder Datenschutz erhöhen.
      </InfoNote>
    </div>
  );
}
