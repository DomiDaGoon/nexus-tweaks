import { OPEN_WHATS_NEW } from "../components/WhatsNew";
import { LANGUAGES, lang, setLanguage, t } from "../lib/i18n";
import { useEffect, useState, type ReactNode } from "react";
import { Languages, Settings as SettingsIcon } from "lucide-react";
import { api, type LicenseStatus } from "../lib/ipc";
import { api, type SelfAutostart } from "../lib/ipc";
import { MODULES } from "../lib/modules";
import { useApp } from "../lib/app-context";
import { Button, Card, PageHeader, Pill, Spinner, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

export function SettingsPage({ version }: { version: string | null }) {
  const { settings, setSettings } = useApp();
  const fb = useFeedback();
  const [interval, setIntervalMs] = useState(1000);
  const [host, setHost] = useState("");
  const [autostart, setAutostart] = useState<SelfAutostart | null>(null);
  const [checking, setChecking] = useState(false);
  const [license, setLicense] = useState<LicenseStatus | null>(null);
  useEffect(() => { api.licenseStatus().then(setLicense).catch(() => setLicense(null)); }, []);
  const checkUpdate = async () => {
    setChecking(true);
    const r = await fb.run(() => api.checkUpdate());
    if (r) {
      if (!r.available) fb.toast("success", t("You have the latest version (v{v}).", { v: r.current }));
      else if (await fb.confirm({ title: t("Update to v{v} available", { v: r.version ?? "" }), body: r.notes ?? t("Download and install now? The app restarts afterwards."), confirmLabel: t("Update now") })) {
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

  const save = async (patch: Parameters<typeof api.updateSettings>[0], msg = t("Saved.")) => {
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
      <Card title={t("Language")} icon={<Languages size={14} />}>
        <p className="mb-3 text-sm text-(--color-muted)">{t("Choose the language of the interface. The app reloads briefly; nothing else changes.")}</p>
        <div className="grid gap-2 sm:grid-cols-2 md:grid-cols-3">
          {LANGUAGES.map((l) => (
            <button key={l.code} onClick={() => setLanguage(l.code)}
              className={`flex items-center justify-between rounded-lg border px-3 py-2 text-left text-sm transition-colors ${lang === l.code ? "border-violet-400/50 bg-violet-500/15 text-white" : "border-(--color-line) hover:bg-white/[0.04]"}`}>
              <span>{l.name}</span>
              <span className="text-xs text-(--color-faint)">{l.english}</span>
            </button>
          ))}
        </div>
        <p className="mt-3 text-xs text-(--color-faint)">{t("Some detailed technical explanations are only available in English and German.")}</p>
      </Card>
      <Card title={t("Monitoring")}>
        <label className="mb-2 block text-sm text-(--color-muted)">{t("Polling interval:")} <span className="font-semibold text-white tabular-nums">{interval} ms</span></label>
        <input type="range" min={500} max={10000} step={250} value={interval} onChange={(e) => setIntervalMs(Number(e.target.value))} className="w-full accent-violet-500" />
        <div className="mt-3 flex items-center gap-3">
          <Button variant="primary" disabled={interval === settings.monitoringIntervalMs} onClick={() => save({ monitoringIntervalMs: interval })}>{t("Apply")}</Button>
          <span className="text-xs text-(--color-faint)">{t("Higher values = less load from WRATH. Live data is only polled on pages that show it and pauses when the window is minimised.")}</span>
        </div>
        <div className="mt-5 flex flex-wrap items-center gap-3">
          <span className="text-sm text-(--color-muted)">{t("Latency target (Dashboard & Benchmark)")}</span>
          <input value={host} onChange={(e) => setHost(e.target.value)} className="h-9 w-56 rounded-lg border border-(--color-line) bg-black/30 px-3 font-mono text-sm outline-none" />
          <Button onClick={saveHost}>{t("Save")}</Button>
        </div>
      </Card>

      <Card title={t("Behaviour")}>
        <div className="space-y-4">
          <SettingRow title={t("Start with Windows")} desc={t("WRATH TWEAKS opens automatically every time you sign in to Windows. Needed for automatic profile activation.")}>
            <Toggle checked={!!autostart?.enabled} disabled={autostart === null} label={t("Start with Windows")} onChange={async (v) => {
              const r = await fb.run(() => api.setSelfAutostart(v, autostart?.minimized ?? false), v ? t("WRATH starts with Windows.") : t("Autostart removed."));
              if (r !== undefined) setAutostart(r);
            }} />
          </SettingRow>
          {autostart?.enabled && (
            <SettingRow title={t("Start minimised")} desc={t("Opens in the taskbar instead of in front of everything.")}>
              <Toggle checked={autostart.minimized} label={t("Start minimised")} onChange={async (v) => {
                const r = await fb.run(() => api.setSelfAutostart(true, v), t("Saved."));
                if (r !== undefined) setAutostart(r);
              }} />
            </SettingRow>
          )}
          <SettingRow title={t("Activate profile automatically when a game starts")} desc={t("Configure per game under Game Profiles.")}>
            <Toggle checked={settings.autoGamingEnabled} onChange={(v) => save({ autoGamingEnabled: v })} />
          </SettingRow>
          <SettingRow title={t("Reduce animations")} desc={t("Saves resources on weaker systems. The Windows “Animation effects” setting is respected as well.")}>
            <Toggle checked={settings.reduceMotion} onChange={(v) => save({ reduceMotion: v })} />
          </SettingRow>
        </div>
      </Card>

      <Card title={t("Module status")}>
        <ul className="divide-y divide-(--color-line)">
          {MODULES.map((m) => (
            <li key={m.id} className="flex items-start gap-3 py-2.5 text-sm">
              <m.icon size={16} className="mt-0.5 text-(--color-muted)" />
              <div className="flex-1">
                <span>{t(m.label)}</span>
                {m.limits && <p className="text-xs text-(--color-faint)">{t(m.limits)}</p>}
              </div>
              {m.status === "ready" ? <Pill color="green">{t("Working")}</Pill> : <Pill color="amber">{t("With limitations")}</Pill>}
            </li>
          ))}
        </ul>
      </Card>

      <Card title={t("License")}>
        <p className="text-sm">{license?.active ? <><span className="font-semibold text-emerald-300">{t("Activated")}</span> <span className="text-(--color-faint)">· {t("Key ID")} {license.keyId}</span></> : <span className="text-amber-200">{t("Not activated")}</span>}</p>
        <p className="mt-1 text-xs text-(--color-faint)">{t("The key is stored on this PC and stays activated after updates.")}</p>
      </Card>
      <Card title={t("Updates & about")}>
        <p className="text-sm text-(--color-muted)">WRATH TWEAKS {version ? `v${version}` : ""} · {t("No telemetry · All data stays local on this PC.")}</p>
        <p className="mt-1 text-xs text-(--color-faint)">{t("Updates only come signed from github.com/DomiDaGoon/nexus-tweaks and are only installed after you confirm.")}</p>
        <div className="mt-3 flex flex-wrap gap-2">
          <Button busy={checking} onClick={checkUpdate}>{t("Check for updates")}</Button>
          <Button onClick={() => window.dispatchEvent(new Event(OPEN_WHATS_NEW))}>{t("What’s new")}</Button>
        </div>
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
