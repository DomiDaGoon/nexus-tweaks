import { t } from "../lib/i18n";
import { useState } from "react";
import { ExternalLink, Globe, Network, Radar, RefreshCw, Wifi } from "lucide-react";
import { api, type DnsBench, type LatencyResult } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const KIND: Record<string, string> = { ethernet: "Ethernet (LAN)", wlan: t("Wi-Fi"), virtual: t("Virtual/VPN"), bluetooth: "Bluetooth", unknown: t("Unknown") };
const PRESETS = [
  { id: "cloudflare", label: "Cloudflare", ips: "1.1.1.1 · 1.0.0.1" },
  { id: "google", label: "Google", ips: "8.8.8.8 · 8.8.4.4" },
  { id: "quad9", label: "Quad9", ips: "9.9.9.9 · 149.112.112.112" },
  { id: "automatic", label: t("Automatic (DHCP)"), ips: t("from the router") },
];
const TARGETS = [
  { host: "1.1.1.1", port: 443, label: "Cloudflare" },
  { host: "8.8.8.8", port: 443, label: "Google" },
  { host: "9.9.9.9", port: 443, label: "Quad9" },
];

/** Official Fortnite ping endpoints from Epic's help article “Fortnite latency and ping troubleshooting”. */
const FORTNITE = [
  { host: "ping-eu.ds.on.epicgames.com", label: "Europe" },
  { host: "ping-nae.ds.on.epicgames.com", label: "NA-East" },
  { host: "ping-nac.ds.on.epicgames.com", label: "NA-Central" },
  { host: "ping-naw.ds.on.epicgames.com", label: "NA-West" },
  { host: "ping-br.ds.on.epicgames.com", label: "Brazil" },
  { host: "ping-me.ds.on.epicgames.com", label: "Middle East" },
  { host: "ping-asia.ds.on.epicgames.com", label: "Asia" },
  { host: "ping-oce.ds.on.epicgames.com", label: "Oceania" },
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
    for (const tg of targets) {
      const r = await fb.run(() => api.measureLatency(tg.host, tg.port, 10));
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
      title: t("Set DNS for “{a}” to {l}?", { a: adapter, l: label }),
      body: <>{t("The current DNS configuration is backed up and can be restored in the Restore Center. Windows asks for admin rights via UAC. The connection may drop briefly.")}<br /><br /><b>{t("Note:")}</b> {t("DNS only affects how fast names are resolved – not the ping during a match.")}</>,
      confirmLabel: t("Change DNS"),
    });
    if (!ok) return;
    setBusy(adapter + profile);
    const r = await fb.run(() => api.setDns(adapter, profile, custom.primary, custom.secondary), t("DNS for “{a}” changed.", { a: adapter }));
    if (r) adapters.set(r);
    setBusy(null);
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Network" subtitle={t("Measure your connection and configure DNS cleanly – without risky TCP registry tweaks.")} icon={<Network size={20} />}
        action={<Button icon={<RefreshCw size={14} />} busy={busy === "flush"} onClick={async () => { setBusy("flush"); await fb.run(() => api.flushDns(), t("DNS cache flushed.")); setBusy(null); }}>{t("Flush DNS cache")}</Button>} />

      <Card title={t("Network adapters")} icon={<Wifi size={14} />}>
        {adapters.error && <ErrorNote message={adapters.error} />}
        {adapters.loading && !adapters.data && <Spinner />}
        {adapters.data?.length === 0 && <Empty>{t("No active IPv4 adapter found.")}</Empty>}
        <div className="grid gap-4 lg:grid-cols-2">
          {adapters.data?.map((a) => (
            <div key={a.guid} className="rounded-xl border border-(--color-line) p-4">
              <div className="mb-2 flex items-center justify-between"><span className="font-semibold">{a.name}</span><Pill color={a.kind === "ethernet" ? "green" : a.kind === "wlan" ? "amber" : "gray"}>{KIND[a.kind]}</Pill></div>
              <Row label="IPv4" value={a.ipv4.join(", ")} />
              <Row label={t("Address via")} value={a.dhcp ? "DHCP" : t("Static")} />
              <Row label="DNS" value={a.dnsStatic.length ? `${a.dnsStatic.join(", ")} (${t("manual")})` : a.dnsDhcp.length ? `${a.dnsDhcp.join(", ")} (${t("automatic")})` : null} />
              <p className="mt-3 mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">{t("DNS profile")}</p>
              <div className="flex flex-wrap gap-2">
                {PRESETS.map((p) => <Button key={p.id} size="sm" busy={busy === a.name + p.id} onClick={() => applyDns(a.name, p.id, p.label)} title={t(p.ips)}>{t(p.label)}</Button>)}
                <Button size="sm" disabled={!custom.primary} busy={busy === a.name + "custom"} onClick={() => applyDns(a.name, "custom", `${custom.primary} ${custom.secondary}`)}>Custom DNS</Button>
              </div>
              {a.kind === "wlan" && <p className="mt-3 text-xs text-amber-200/80">{t("Wi-Fi typically has more jitter and packet loss than a cable. For competitive gaming, LAN is the most effective network optimisation.")}</p>}
            </div>
          ))}
        </div>
        <div className="mt-4 flex flex-wrap items-center gap-2 text-sm">
          <span className="text-(--color-muted)">Custom DNS:</span>
          <input value={custom.primary} onChange={(e) => setCustom({ ...custom, primary: e.target.value })} placeholder={t("Primary (IPv4)")} className="h-8 w-36 rounded-lg border border-(--color-line) bg-black/30 px-2 font-mono text-xs outline-none" />
          <input value={custom.secondary} onChange={(e) => setCustom({ ...custom, secondary: e.target.value })} placeholder={t("Secondary (optional)")} className="h-8 w-36 rounded-lg border border-(--color-line) bg-black/30 px-2 font-mono text-xs outline-none" />
        </div>
      </Card>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card title={t("Latency, jitter & packet loss")} icon={<Radar size={14} />}>
          <div className="mb-3 flex flex-wrap gap-2">
            <input value={host} onChange={(e) => setHost(e.target.value)} className="h-9 min-w-0 flex-1 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none" placeholder={t("Host or IP")} />
            <input type="number" value={port} onChange={(e) => setPort(Number(e.target.value))} className="h-9 w-20 rounded-lg border border-(--color-line) bg-black/30 px-2 text-sm outline-none" />
            <Button variant="primary" busy={latBusy} onClick={() => testLatency([{ host, port }])}>{t("Test")}</Button>
            <Button busy={latBusy} onClick={() => testLatency(TARGETS)}>{t("Compare 3 servers")}</Button>
          </div>
          {lat.length === 0 ? <p className="text-sm text-(--color-faint)">{t("10 measurements per target via TCP connection setup.")}</p> : (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">{t("Target")}</th><th>Ø</th><th>Min/Max</th><th>Jitter</th><th>{t("Loss")}</th></tr></thead>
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
          <p className="mt-3 text-xs text-(--color-faint)">{t("This measures the TCP handshake time – a realistic value for the network path. In-game ping also depends on the game server and its location.")}</p>
        </Card>

        <Card title="DNS-Benchmark" icon={<Globe size={14} />} action={<Button size="sm" variant="primary" busy={dnsBusy} onClick={benchDns}>{t("Measure")}</Button>}>
          {dnsBusy && <Spinner label={t("Querying 10 domains directly at each server…")} />}
          {!dnsBusy && !dns && <p className="text-sm text-(--color-faint)">{t("Measures the pure resolution time directly at each DNS server (without the Windows cache). A custom DNS you entered is measured too.")}</p>}
          {!dnsBusy && dns && (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">Server</th><th>Ø</th><th>Min/Max</th><th>{t("Answers")}</th></tr></thead>
              <tbody>
                {[...dns].sort((a, b) => (a.avgMs ?? 1e9) - (b.avgMs ?? 1e9)).map((d, i) => (
                  <tr key={d.server} className="border-t border-(--color-line)">
                    <td className="py-2">{d.label} {i === 0 && d.avgMs != null && <Pill color="green">{t("Fastest")}</Pill>}<span className="block font-mono text-xs text-(--color-faint)">{d.server}</span></td>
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

      <FortniteServers />

      <InfoNote>
        <b>{t("DNS time ≠ gaming ping.")}</b> {t("The DNS server is only asked which IP a server has when connecting. After that, game traffic flows directly – a faster DNS doesn’t lower ping while playing. It can slightly improve loading of websites/launchers and increase reliability or privacy.")}
      </InfoNote>
    </div>
  );
}

function FortniteServers() {
  const fb = useFeedback();
  const [res, setRes] = useState<Record<string, LatencyResult>>({});
  const [busy, setBusy] = useState<string | null>(null);
  const test = async (hosts: typeof FORTNITE) => {
    for (const h of hosts) {
      setBusy(h.host);
      const r = await fb.run(() => api.measureIcmp(h.host, 20));
      if (r) setRes((m) => ({ ...m, [h.host]: r }));
    }
    setBusy(null);
  };
  return (
    <Card title={t("Fortnite servers (official Epic ping endpoints)")} icon={<Radar size={14} />}
      action={<Button size="sm" variant="primary" busy={busy !== null} onClick={() => test(FORTNITE)}>{t("Test all regions")}</Button>}>
      <p className="mb-3 text-sm text-(--color-muted)">{t("20 ICMP pings per region, like Epic’s own test. Epic: packet loss should be 0 % and minimum and maximum should be close together (low jitter).")}</p>
      <table className="w-full text-sm">
        <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">{t("Region")}</th><th>Ø</th><th>Min/Max</th><th>Jitter</th><th>{t("Loss")}</th><th /></tr></thead>
        <tbody>
          {FORTNITE.map((h) => {
            const r = res[h.host];
            return (
              <tr key={h.host} className="border-t border-(--color-line)">
                <td className="py-2">{t(h.label)}<span className="block font-mono text-xs text-(--color-faint)">{h.host}</span></td>
                <td className="font-semibold tabular-nums">{r ? ms(r.avgMs) : "–"}</td>
                <td className="tabular-nums text-(--color-muted)">{r ? `${ms(r.minMs)} / ${ms(r.maxMs)}` : "–"}</td>
                <td className="tabular-nums">{r ? ms(r.jitterMs) : "–"}</td>
                <td className={r ? (r.lossPercent > 0 ? "text-red-300" : "text-emerald-300") : ""}>{r ? `${r.lossPercent.toFixed(0)} %` : "–"}</td>
                <td className="text-right"><Button size="sm" busy={busy === h.host} disabled={busy !== null && busy !== h.host} onClick={() => test([h])}>{t("Test")}</Button></td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="mt-3 text-xs text-(--color-faint)">{t("Epic’s tips for lower, steadier ping: use a LAN cable, avoid big downloads or streams on the same network while playing, turn on QoS/gaming mode on the router if available, and choose a Subregion Preference in Fortnite (Settings → Game → Language and Region). Fortnite itself uses UDP; some networks treat ICMP differently, so in-game ping can differ.")}</p>
      <Button size="sm" className="mt-3" icon={<ExternalLink size={12} />} onClick={() => api.openExternal("help:fortnite-ping")}>{t("Epic: Fortnite latency and ping troubleshooting")}</Button>
    </Card>
  );
}
