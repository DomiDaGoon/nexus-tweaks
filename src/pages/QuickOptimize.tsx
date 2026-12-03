import { useState } from "react";
import { Power, RotateCcw, Sparkles, Square } from "lucide-react";
import { api, type ProfileReport } from "../lib/ipc";
import { PROFILE_NAMES, useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, ErrorNote, InfoNote, PageHeader, Pill, Spinner } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";
import { ReportView } from "./Dashboard";

export function QuickOptimize() {
  const { settings, reloadSettings } = useApp();
  const fb = useFeedback();
  const profiles = useLoad(() => api.listProfiles());
  const tweaks = useLoad(() => api.listTweaks());
  const [busy, setBusy] = useState<string | null>(null);
  const [report, setReport] = useState<ProfileReport | null>(null);
  const [editCustom, setEditCustom] = useState(false);
  const [draft, setDraft] = useState<Set<string>>(new Set());
  const session = settings?.session ?? null;

  const apply = async (id: string, name: string, changes: string[]) => {
    const ok = await fb.confirm({
      title: `${name} aktivieren?`,
      body: (
        <>
          <p className="mb-2">Folgende Einstellungen werden geprüft und – falls abweichend – geändert:</p>
          <ul className="mb-3 list-disc space-y-0.5 pl-5">{changes.map((c) => <li key={c}>{c}</li>)}</ul>
          <p>Jeder alte Wert wird vorher gesichert. „Gaming Mode beenden“ stellt alles wieder her.</p>
        </>
      ),
      confirmLabel: "Aktivieren",
    });
    if (!ok) return;
    setBusy(id);
    const r = await fb.run(() => api.applyProfile(id), (r) => `${name} aktiv – ${r.applied.length} Änderungen.`);
    if (r) setReport(r);
    await reloadSettings();
    setBusy(null);
  };

  const stop = async () => {
    setBusy("stop");
    await fb.run(() => api.stopGamingMode(), (r) => `Gaming Mode beendet – ${r.ok.length} Änderungen zurückgesetzt.${r.failed.length ? ` ${r.failed.length} fehlgeschlagen (siehe Restore Center).` : ""}`);
    setReport(null);
    await reloadSettings();
    setBusy(null);
  };

  const defaults = async () => {
    const ok = await fb.confirm({
      title: "Alle NEXUS-Änderungen zurücksetzen?",
      body: "Jede noch aktive Änderung, die NEXUS vorgenommen hat, wird auf den gesicherten Ursprungswert zurückgesetzt (Default Windows). Einstellungen, die du außerhalb von NEXUS geändert hast, bleiben unberührt.",
      confirmLabel: "Alles zurücksetzen",
      danger: true,
    });
    if (!ok) return;
    setBusy("defaults");
    await fb.run(() => api.restoreDefaults(), (r) => `${r.ok.length} Änderungen zurückgesetzt.${r.failed.length ? ` ${r.failed.length} fehlgeschlagen.` : ""}`);
    await reloadSettings();
    setBusy(null);
  };

  const saveCustom = async () => {
    const r = await fb.run(() => api.setCustomProfile([...draft]), "Custom Profile gespeichert.");
    if (r) {
      profiles.set(r);
      setEditCustom(false);
      await reloadSettings();
    }
  };

  return (
    <div className="mx-auto max-w-6xl">
      <PageHeader title="Quick Optimize" subtitle="Ein Klick – vollständig dokumentiert und rückgängig machbar." icon={<Sparkles size={20} />} />

      {session && (
        <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-violet-400/30 bg-violet-500/10 p-4">
          <div>
            <p className="font-semibold">{PROFILE_NAMES[session.profileId] ?? session.profileId} ist aktiv{session.auto && session.game ? ` (automatisch für ${session.game})` : ""}</p>
            <p className="text-sm text-(--color-muted)">Seit {new Date(session.startedMs).toLocaleTimeString("de-DE")}. Beim Beenden werden alle Änderungen dieser Sitzung zurückgesetzt.</p>
          </div>
          <Button variant="danger" icon={<Square size={14} />} busy={busy === "stop"} onClick={stop}>Gaming Mode beenden</Button>
        </div>
      )}

      {report && <Card className="mb-4" title="Ergebnis"><ReportView report={report} /></Card>}
      {profiles.error && <ErrorNote message={profiles.error} />}
      {profiles.loading && !profiles.data && <Spinner />}

      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        {profiles.data?.map((p) => (
          <Card key={p.id} title={p.name} icon={<Power size={14} />}
            action={session?.profileId === p.id ? <Pill color="green">Aktiv</Pill> : p.id === "gaming" ? <Pill color="violet">Empfohlen</Pill> : undefined}>
            <p className="mb-3 text-sm text-(--color-muted)">{p.description}</p>
            {p.changes.length > 0 ? (
              <ul className="mb-4 space-y-1 text-xs text-(--color-faint)">{p.changes.map((c) => <li key={c}>• {c}</li>)}</ul>
            ) : <p className="mb-4 text-xs text-(--color-faint)">Noch keine Tweaks ausgewählt.</p>}
            <div className="flex flex-wrap gap-2">
              <Button variant="primary" disabled={!!session || p.changes.length === 0} busy={busy === p.id}
                title={session ? "Zuerst aktiven Gaming Mode beenden" : undefined}
                onClick={() => apply(p.id, p.name, p.changes)}>
                {p.id === "gaming" ? "APPLY GAMING MODE" : "Aktivieren"}
              </Button>
              {p.id === "custom" && (
                <Button onClick={() => { setDraft(new Set(p.tweaks)); setEditCustom(true); }}>Bearbeiten</Button>
              )}
            </div>
          </Card>
        ))}
        <Card title="Default Windows" icon={<RotateCcw size={14} />}>
          <p className="mb-4 text-sm text-(--color-muted)">Setzt alle von NEXUS vorgenommenen, noch aktiven Änderungen auf die gesicherten Ursprungswerte zurück.</p>
          <Button variant="danger" busy={busy === "defaults"} onClick={defaults}>Alles zurücksetzen</Button>
        </Card>
      </div>

      {editCustom && (
        <Card className="mt-4" title="Custom Profile bearbeiten"
          action={<div className="flex gap-2"><Button onClick={() => setEditCustom(false)}>Abbrechen</Button><Button variant="primary" onClick={saveCustom}>Speichern ({draft.size})</Button></div>}>
          <InfoNote>Tweaks mit Adminrechten lösen beim Aktivieren eine Windows-Bestätigung (UAC) aus und werden beim automatischen Spielstart übersprungen.</InfoNote>
          <div className="mt-3 grid gap-2 md:grid-cols-2">
            {tweaks.data?.map((t) => (
              <label key={t.id} className="flex cursor-pointer items-start gap-3 rounded-lg border border-(--color-line) p-3 hover:bg-white/[0.03]">
                <input type="checkbox" className="mt-1 h-4 w-4 accent-violet-500" checked={draft.has(t.id)}
                  onChange={() => setDraft((d) => { const n = new Set(d); n.has(t.id) ? n.delete(t.id) : n.add(t.id); return n; })} />
                <span>
                  <span className="text-sm font-medium">{t.name}</span>
                  {t.needsAdmin && <span className="ml-2"><Pill color="amber">Admin</Pill></span>}
                  <span className="block text-xs text-(--color-faint)">{t.description}</span>
                </span>
              </label>
            ))}
          </div>
        </Card>
      )}
    </div>
  );
}
