import { locale, t } from "../lib/i18n";
import { useEffect, useState } from "react";
import { Archive, FolderOpen, Layers, Plus, RefreshCw, RotateCcw, Trash2 } from "lucide-react";
import { api, type BackupManifest, type Game } from "../lib/ipc";
import { PROFILE_NAMES, useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { bytes } from "../lib/format";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Row, Spinner, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const SUPPORT: Record<string, { label: string; color: string }> = {
  yes: { label: t("Supported"), color: "green" },
  no: { label: t("Not supported"), color: "gray" },
  unknown: { label: t("Check in game"), color: "amber" },
};
const SOURCE: Record<string, string> = { steam: "Steam", epic: "Epic Games", riot: "Riot Client", path: t("Default path"), manual: t("Added manually") };

export function GameProfiles() {
  const { settings, setSettings } = useApp();
  const fb = useFeedback();
  const games = useLoad(() => api.listGames(false));
  const [sel, setSel] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const selected = games.data?.find((g) => g.id === sel) ?? games.data?.find((g) => g.installed) ?? null;

  const refresh = async () => {
    setRefreshing(true);
    const r = await fb.run(() => api.listGames(true));
    if (r) games.set(r);
    setRefreshing(false);
  };

  const setAuto = async (patch: { autoGamingEnabled?: boolean; autoGamingProfile?: string }) => {
    const s = await fb.run(() => api.updateSettings(patch), patch.autoGamingEnabled === undefined ? undefined : patch.autoGamingEnabled ? t("Automatic profile activation on.") : t("Automatic profile activation off."));
    if (s) setSettings(s);
  };

  return (
    <div className="mx-auto max-w-7xl">
      <PageHeader title="Game Profiles" subtitle={t("Detected via Steam, Epic, Riot and default paths. Game files and anti-cheat are never changed.")} icon={<Layers size={20} />}
        action={<div className="flex gap-2"><Button icon={<RefreshCw size={14} />} busy={refreshing} onClick={refresh}>{t("Scan again")}</Button><Button variant="primary" icon={<Plus size={14} />} onClick={() => setAdding(true)}>{t("Add game")}</Button></div>} />

      <Card className="mb-4">
        <div className="flex flex-wrap items-center gap-4">
          <Toggle checked={settings?.autoGamingEnabled ?? false} onChange={(v) => setAuto({ autoGamingEnabled: v })} label={t("Auto profile")} />
          <div className="min-w-60 flex-1">
            <p className="font-medium">{t("Activate profile automatically when a game starts")}</p>
            <p className="text-xs text-(--color-faint)">{t("Checks running processes every 5 s. Everything is reverted when the game closes. Admin tweaks are skipped.")}</p>
          </div>
          <label className="flex items-center gap-2 text-sm text-(--color-muted)">{t("Default profile")}
            <select value={settings?.autoGamingProfile ?? "gaming"} onChange={(e) => setAuto({ autoGamingProfile: e.target.value })} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
              {Object.entries(PROFILE_NAMES).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
            </select>
          </label>
        </div>
      </Card>

      {adding && <AddGame onClose={() => setAdding(false)} onAdded={(g) => { games.set(g); setAdding(false); }} />}
      {games.error && <ErrorNote message={games.error} />}
      {games.loading && !games.data && <Spinner label={t("Searching for installed games…")} />}

      {games.data && (
        <div className="grid gap-4 lg:grid-cols-[300px_1fr]">
          <div className="glass h-fit divide-y divide-(--color-line) overflow-hidden">
            {games.data.map((g) => (
              <button key={g.id} onClick={() => setSel(g.id)}
                className={`flex w-full items-center justify-between gap-2 px-4 py-3 text-left text-sm transition-colors ${selected?.id === g.id ? "bg-violet-500/10" : "hover:bg-white/[0.03]"} ${g.installed ? "" : "opacity-45"}`}>
                <span className="truncate font-medium">{g.name}</span>
                {g.installed ? <Pill color="green">{g.source ? SOURCE[g.source] ?? g.source : t("Installed")}</Pill> : <Pill>{t("Not found")}</Pill>}
              </button>
            ))}
          </div>
          {selected ? <GameDetail key={selected.id} game={selected} onGames={games.set} /> : <Empty>{t("No game selected.")}</Empty>}
        </div>
      )}
    </div>
  );
}

function AddGame({ onClose, onAdded }: { onClose: () => void; onAdded: (g: Game[]) => void }) {
  const fb = useFeedback();
  const [name, setName] = useState("");
  const [exe, setExe] = useState("");
  const pick = async () => {
    const p = await fb.run(() => api.pickExe());
    if (p) {
      setExe(p);
      if (!name) setName(p.split("\\").pop()?.replace(/\.exe$/i, "") ?? "");
    }
  };
  const add = async () => {
    const r = await fb.run(() => api.addCustomGame(name, exe), t("“{n}” added.", { n: name }));
    if (r) onAdded(r);
  };
  return (
    <Card className="mb-4" title={t("Add game manually")}>
      <div className="grid gap-3 md:grid-cols-[1fr_2fr_auto]">
        <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Name" className="h-9 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none focus:border-violet-400/40" />
        <div className="flex gap-2">
          <input value={exe} onChange={(e) => setExe(e.target.value)} placeholder={t("C:\\…\\Game.exe")} className="h-9 min-w-0 flex-1 rounded-lg border border-(--color-line) bg-black/30 px-3 font-mono text-xs outline-none focus:border-violet-400/40" />
          <Button onClick={pick} icon={<FolderOpen size={14} />}>{t("Browse")}</Button>
        </div>
        <div className="flex gap-2">
          <Button onClick={onClose}>{t("Cancel")}</Button>
          <Button variant="primary" disabled={!name.trim() || !exe.trim()} onClick={add}>{t("Add")}</Button>
        </div>
      </div>
    </Card>
  );
}

function GameDetail({ game: g, onGames }: { game: Game; onGames: (g: Game[]) => void }) {
  const { settings, setSettings } = useApp();
  const fb = useFeedback();
  const [backups, setBackups] = useState<BackupManifest[] | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  useEffect(() => { api.listGameBackups(g.id).then(setBackups).catch(() => setBackups([])); }, [g.id]);
  const existingConfigs = g.configs.filter((c) => c.exists);

  const backup = async () => {
    setBusy("backup");
    const r = await fb.run(() => api.backupGameConfig(g.id), (m) => t("Backup created ({s}).", { s: bytes(m.bytes) }));
    if (r) setBackups(await api.listGameBackups(g.id));
    setBusy(null);
  };
  const restore = async (b: BackupManifest) => {
    const ok = await fb.confirm({
      title: t("Restore configuration?"),
      body: t("The configuration from {d} will be copied back. The current state is backed up automatically first. Please close the game first.", { d: new Date(b.createdMs).toLocaleString(locale) }),
      confirmLabel: t("Restore"),
    });
    if (!ok) return;
    setBusy(b.id);
    await fb.run(() => api.restoreGameConfig(g.id, b.id), t("Configuration restored."));
    setBackups(await api.listGameBackups(g.id));
    setBusy(null);
  };
  const gpuPref = async (p: 0 | 1 | 2) => {
    setBusy("gpu");
    const r = await fb.run(() => api.setGpuPreference(g.id, p), t("GPU preference saved (applies the next time the game starts)."));
    if (r) onGames(r);
    setBusy(null);
  };
  const setProfile = async (p: string) => {
    const s = await fb.run(() => api.setGameProfile(g.id, p === "" ? null : p), t("Profile linked."));
    if (s) setSettings(s);
  };
  const remove = async () => {
    const ok = await fb.confirm({ title: t("Remove “{n}”?", { n: g.name }), body: t("Only the entry in WRATH is removed – the game stays installed."), confirmLabel: t("Remove"), danger: true });
    if (!ok) return;
    const r = await fb.run(() => api.removeCustomGame(g.id), t("Entry removed."));
    if (r) onGames(r);
  };

  return (
    <div className="space-y-4">
      <Card title={g.name} action={g.custom ? <Button size="sm" variant="danger" icon={<Trash2 size={12} />} onClick={remove}>{t("Remove")}</Button> : undefined}>
        {!g.installed && <InfoNote tone="warn">{t("This game was not found. If it is installed, add it with its .exe via “Add game”.")}</InfoNote>}
        <Row label={t("Source")} value={g.source ? SOURCE[g.source] ?? g.source : null} />
        <Row label={t("Install path")} value={g.installDir} action={g.installDir ? <button className="text-(--color-faint) hover:text-violet-300" onClick={() => api.revealPath(g.installDir!)}><FolderOpen size={13} /></button> : undefined} />
        <Row label={t("Executable")} value={g.exe?.split("\\").pop() ?? null} />
        <Row label={t("Process name(s)")} value={g.processNames.join(", ") || null} />
        <Row label={t("Last played")} value={g.lastPlayedMs ? new Date(g.lastPlayedMs).toLocaleString(locale) : null} reason={t("Only readable for Steam games")} />
        <div className="mt-3 flex flex-wrap gap-2">
          <span className="text-sm text-(--color-muted)">NVIDIA Reflex:</span><Pill color={SUPPORT[g.reflex]!.color}>{SUPPORT[g.reflex]!.label}</Pill>
          <span className="ml-3 text-sm text-(--color-muted)">AMD Anti-Lag 2:</span><Pill color={SUPPORT[g.antiLag2]!.color}>{SUPPORT[g.antiLag2]!.label}</Pill>
        </div>
      </Card>

      <div className="grid gap-4 xl:grid-cols-2">
        <Card title={t("Individual profile")}>
          <label className="mb-3 block text-sm text-(--color-muted)">{t("Activate when this game starts:")}
            <select value={settings?.gameProfiles[g.id] ?? ""} onChange={(e) => setProfile(e.target.value)} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
              <option value="">{t("Default profile")} ({PROFILE_NAMES[settings?.autoGamingProfile ?? "gaming"]})</option>
              {Object.entries(PROFILE_NAMES).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
            </select>
          </label>
          {!settings?.autoGamingEnabled && <p className="text-xs text-amber-200/80">{t("Automatic profile activation is turned off above.")}</p>}
          <p className="mt-4 mb-1 text-sm text-(--color-muted)">{t("GPU preference (Windows graphics setting)")}</p>
          <div className="flex flex-wrap gap-2">
            {([[0, "Let Windows decide"], [1, "Power saving"], [2, "High performance"]] as const).map(([v, l]) => (
              <Button key={v} size="sm" variant={(g.gpuPreference ?? 0) === v ? "primary" : "ghost"} disabled={!g.exe} busy={busy === "gpu"} onClick={() => gpuPref(v)}>{t(l)}</Button>
            ))}
          </div>
          <p className="mt-2 text-xs text-(--color-faint)">{t("Important for laptops with two GPUs: “High performance” forces the dedicated graphics card.")}</p>
        </Card>

        <Card title={t("Recommendations")}>
          <ul className="space-y-2 text-sm text-(--color-muted)">{g.tips.map((tip) => <li key={tip}>• {t(tip)}</li>)}</ul>
        </Card>
      </div>

      <Card title={t("Configuration files")} icon={<Archive size={14} />}
        action={<Button size="sm" variant="primary" disabled={existingConfigs.length === 0} busy={busy === "backup"} onClick={backup}>Config Backup</Button>}>
        {g.configs.length === 0 ? <Empty>{t("No configuration paths are known for this game.")}</Empty> : (
          <ul className="space-y-1.5">
            {g.configs.map((c) => (
              <li key={c.path} className="flex items-center justify-between gap-3 text-xs">
                <span className={`truncate font-mono ${c.exists ? "" : "text-(--color-faint) line-through"}`} title={c.path}>{c.path}</span>
                <span className="flex shrink-0 items-center gap-2 text-(--color-faint)">
                  {c.exists ? bytes(c.bytes) : t("not present")}
                  {c.exists && <button onClick={() => api.revealPath(c.path)} className="hover:text-violet-300"><FolderOpen size={13} /></button>}
                </span>
              </li>
            ))}
          </ul>
        )}
        <p className="mt-4 mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">Backups</p>
        {backups === null ? <Spinner /> : backups.length === 0 ? <p className="text-sm text-(--color-faint)">{t("No backups yet.")}</p> : (
          <ul className="space-y-1.5">
            {backups.map((b) => (
              <li key={b.id} className="flex items-center justify-between gap-3 text-sm">
                <span>{new Date(b.createdMs).toLocaleString(locale)} <span className="text-xs text-(--color-faint)">· {t(b.note)} · {bytes(b.bytes)}</span></span>
                <Button size="sm" icon={<RotateCcw size={12} />} busy={busy === b.id} onClick={() => restore(b)}>Config Restore</Button>
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  );
}
