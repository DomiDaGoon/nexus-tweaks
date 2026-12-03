import { useEffect, useState, type ReactNode } from "react";
import { Settings as SettingsIcon } from "lucide-react";
import { api } from "../lib/ipc";
import { MODULES } from "../lib/modules";
import { useApp } from "../lib/app-context";
import { Button, Card, PageHeader, Pill, Spinner, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

export function SettingsPage({ version }: { version: string | null }) {
  const { settings, setSettings } = useApp();
  const fb = useFeedback();
  const [interval, setIntervalMs] = useState(1000);
  const [host, setHost] = useState("");
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [checking, setChecking] = useState(false);
  const checkUpdate = async () => {
    setChecking(true);
    const r = await fb.run(() => api.checkUpdate());
    if (r) {
      if (!r.available) fb.toast("success", `Du hast die neueste Version (v${r.current}).`);
      else if (await fb.confirm({ title: `Update auf v${r.version} verfügbar`, body: r.notes ?? "Jetzt herunterladen und installieren? Die App startet danach neu.", confirmLabel: "Jetzt aktualisieren" })) {
        await fb.run(() => api.installUpdate());
      }
    }
    setChecking(false);
  };

  useEffect(() => {
    if (settings) {
      setIntervalMs(settings.monitoringIntervalMs);
      setHost(`${settings.latencyHost}:${settings.latencyPort}`);
    }
  }, [settings]);
  useEffect(() => { api.getSelfAutostart().then(setAutostart).catch(() => setAutostart(null)); }, []);

  if (!settings) return <Spinner />;

  const save = async (patch: Parameters<typeof api.updateSettings>[0], msg = "Gespeichert.") => {
    const s = await fb.run(() => api.updateSettings(patch), msg);
    if (s) setSettings(s);
  };
  const saveHost = () => {
    const [h, p] = host.split(":");
    void save({ latencyHost: (h ?? "").trim(), latencyPort: Number(p || 443) });
  };

  return (
    <div className="mx-auto max-w-4xl space-y-4">
      <PageHeader title="Settings" icon={<SettingsIcon size={20} />} />
      <Card title="Monitoring">
        <label className="mb-2 block text-sm text-(--color-muted)">Abfrageintervall: <span className="font-semibold text-white tabular-nums">{interval} ms</span></label>
        <input type="range" min={500} max={10000} step={250} value={interval} onChange={(e) => setIntervalMs(Number(e.target.value))} className="w-full accent-violet-500" />
        <div className="mt-3 flex items-center gap-3">
          <Button variant="primary" disabled={interval === settings.monitoringIntervalMs} onClick={() => save({ monitoringIntervalMs: interval })}>Übernehmen</Button>
          <span className="text-xs text-(--color-faint)">Höhere Werte = weniger Last durch NEXUS. Live-Daten werden nur auf Seiten abgefragt, die sie anzeigen, und pausieren bei minimiertem Fenster.</span>
        </div>
        <div className="mt-5 flex flex-wrap items-center gap-3">
          <span className="text-sm text-(--color-muted)">Latenz-Ziel (Dashboard &amp; Benchmark)</span>
          <input value={host} onChange={(e) => setHost(e.target.value)} className="h-9 w-56 rounded-lg border border-(--color-line) bg-black/30 px-3 font-mono text-sm outline-none" />
          <Button onClick={saveHost}>Speichern</Button>
        </div>
      </Card>

      <Card title="Verhalten">
        <div className="space-y-4">
          <SettingRow title="Mit Windows starten (minimiert)" desc="Nötig, damit die automatische Profilaktivierung ohne manuelles Öffnen funktioniert.">
            <Toggle checked={!!autostart} disabled={autostart === null} onChange={async (v) => { const r = await fb.run(() => api.setSelfAutostart(v), v ? "NEXUS startet mit Windows." : "Autostart entfernt."); if (r !== undefined) setAutostart(r); }} />
          </SettingRow>
          <SettingRow title="Profil beim Spielstart automatisch aktivieren" desc="Konfiguration pro Spiel unter Game Profiles.">
            <Toggle checked={settings.autoGamingEnabled} onChange={(v) => save({ autoGamingEnabled: v })} />
          </SettingRow>
          <SettingRow title="Animationen reduzieren" desc="Spart Ressourcen auf schwächeren Systemen. Die Windows-Einstellung „Animationseffekte“ wird zusätzlich beachtet.">
            <Toggle checked={settings.reduceMotion} onChange={(v) => save({ reduceMotion: v })} />
          </SettingRow>
        </div>
      </Card>

      <Card title="Modulstatus">
        <ul className="divide-y divide-(--color-line)">
          {MODULES.map((m) => (
            <li key={m.id} className="flex items-start gap-3 py-2.5 text-sm">
              <m.icon size={16} className="mt-0.5 text-(--color-muted)" />
              <div className="flex-1">
                <span>{m.label}</span>
                {m.limits && <p className="text-xs text-(--color-faint)">{m.limits}</p>}
              </div>
              {m.status === "ready" ? <Pill color="green">Funktionsfähig</Pill> : <Pill color="amber">Mit Einschränkungen</Pill>}
            </li>
          ))}
        </ul>
      </Card>

      <Card title="Updates & Über">
        <p className="text-sm text-(--color-muted)">NEXUS TWEAKS {version ? `v${version}` : ""} · Keine Telemetrie · Alle Daten bleiben lokal auf diesem PC.</p>
        <p className="mt-1 text-xs text-(--color-faint)">Updates kommen ausschließlich signiert aus github.com/DomiDaGoon/nexus-tweaks und werden nur nach deiner Bestätigung installiert.</p>
        <Button className="mt-3" busy={checking} onClick={checkUpdate}>Nach Updates suchen</Button>
      </Card>
    </div>
  );
}

function SettingRow({ title, desc, children }: { title: string; desc: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-4">
      <div><p className="font-medium">{title}</p><p className="text-xs text-(--color-faint)">{desc}</p></div>
      {children}
    </div>
  );
}
