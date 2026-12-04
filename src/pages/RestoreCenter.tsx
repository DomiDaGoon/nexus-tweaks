import { useMemo, useState } from "react";
import { Download, History, LifeBuoy, RotateCcw, Upload } from "lucide-react";
import { api, type ChangeRecord } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Tabs } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const STATE: Record<string, { label: string; color: string }> = {
  applied: { label: "Aktiv", color: "green" },
  reverted: { label: "Rückgängig gemacht", color: "gray" },
  failed: { label: "Fehlgeschlagen", color: "red" },
  interrupted: { label: "Unterbrochen", color: "amber" },
  pending: { label: "Läuft", color: "cyan" },
};

export function RestoreCenter() {
  const { reloadSettings, setSettings } = useApp();
  const fb = useFeedback();
  const { data, error, loading, set, reload } = useLoad(() => api.listChanges());
  const [filter, setFilter] = useState<"active" | "all">("active");
  const [busy, setBusy] = useState<string | null>(null);

  const list = useMemo(() => (data ?? []).filter((c) => filter === "all" || c.state === "applied" || c.state === "interrupted"), [data, filter]);
  const sessions = useMemo(() => {
    const m = new Map<string, ChangeRecord[]>();
    for (const c of list) m.set(c.sessionId, [...(m.get(c.sessionId) ?? []), c]);
    return [...m.entries()];
  }, [list]);
  const activeCount = (data ?? []).filter((c) => c.state === "applied" || c.state === "interrupted").length;

  const undo = async (c: ChangeRecord) => {
    setBusy(c.id);
    const r = await fb.run(() => api.undoChange(c.id), `„${c.title}“ rückgängig gemacht.`);
    if (r) set(r);
    setBusy(null);
  };
  const undoSession = async (id: string, n: number) => {
    const ok = await fb.confirm({ title: `${n} Änderungen dieser Sitzung rückgängig machen?`, body: "Alle noch aktiven Änderungen dieser Sitzung werden in umgekehrter Reihenfolge auf ihre gesicherten Werte zurückgesetzt.", confirmLabel: "Rückgängig machen" });
    if (!ok) return;
    setBusy(id);
    await fb.run(() => api.undoSession(id), (r) => `${r.ok.length} zurückgesetzt${r.failed.length ? `, ${r.failed.length} fehlgeschlagen` : ""}.`);
    await reload();
    await reloadSettings();
    setBusy(null);
  };
  const undoAll = async () => {
    const ok = await fb.confirm({ title: `Alle ${activeCount} aktiven Änderungen rückgängig machen?`, body: "Setzt alles, was WRATH geändert hat, auf die gesicherten Ursprungswerte zurück.", confirmLabel: "Alles rückgängig", danger: true });
    if (!ok) return;
    setBusy("all");
    await fb.run(() => api.restoreDefaults(), (r) => `${r.ok.length} zurückgesetzt${r.failed.length ? `, ${r.failed.length} fehlgeschlagen` : ""}.`);
    await reload();
    await reloadSettings();
    setBusy(null);
  };
  const restorePoint = async () => {
    setBusy("rp");
    await fb.run(() => api.createRestorePoint(), "Wiederherstellungspunkt angefordert. Hinweis: Windows legt standardmäßig höchstens einen Punkt pro 24 Stunden an.");
    setBusy(null);
  };
  const importProfile = async () => {
    const s = await fb.run(() => api.importProfile());
    if (s) {
      setSettings(s);
      fb.toast("success", "Profil importiert (Custom Profile, Favoriten, Spielzuordnungen).");
    }
  };
  const clear = async () => {
    const n = await fb.run(() => api.clearHistory(), (n) => `${n} abgeschlossene Einträge entfernt.`);
    if (n != null) await reload();
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Restore Center" subtitle="Jede Änderung wird vorher gesichert, danach geprüft und ist einzeln rückgängig machbar." icon={<History size={20} />} />

      <div className="grid gap-4 md:grid-cols-3">
        <Card title="Alles zurücksetzen" icon={<RotateCcw size={14} />}>
          <p className="mb-3 text-sm text-(--color-muted)">{activeCount} aktive Änderungen von WRATH.</p>
          <Button variant="danger" disabled={activeCount === 0} busy={busy === "all"} onClick={undoAll}>Alle rückgängig machen</Button>
        </Card>
        <Card title="Windows-Wiederherstellungspunkt" icon={<LifeBuoy size={14} />}>
          <p className="mb-3 text-sm text-(--color-muted)">Zusätzliche Absicherung über die Windows-Systemwiederherstellung (UAC, Computerschutz muss aktiv sein).</p>
          <div className="flex flex-wrap gap-2">
            <Button busy={busy === "rp"} onClick={restorePoint}>Punkt erstellen</Button>
            <Button variant="subtle" onClick={() => api.openExternal("control:sysprotect")}>Computerschutz</Button>
          </div>
        </Card>
        <Card title="Export & Import" icon={<Download size={14} />}>
          <div className="flex flex-wrap gap-2">
            <Button size="sm" icon={<Download size={12} />} onClick={() => fb.run(() => api.exportData("journal"), (p) => `Gespeichert: ${p}`)}>Protokoll exportieren</Button>
            <Button size="sm" icon={<Download size={12} />} onClick={() => fb.run(() => api.exportData("profile"), (p) => `Gespeichert: ${p}`)}>Profil exportieren</Button>
            <Button size="sm" icon={<Upload size={12} />} onClick={importProfile}>Profil importieren</Button>
          </div>
          <p className="mt-2 text-xs text-(--color-faint)">Exporte landen im Download-Ordner.</p>
        </Card>
      </div>

      <Tabs tabs={[{ id: "active", label: "Aktive Änderungen", count: activeCount }, { id: "all", label: "Gesamtes Änderungsprotokoll", count: data?.length }]} active={filter} onChange={setFilter} />
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner />}
      {data && sessions.length === 0 && <Empty>{filter === "active" ? "Keine aktiven Änderungen – dein System ist im Originalzustand (bezogen auf WRATH)." : "Noch keine Einträge."}</Empty>}

      <div className="space-y-3">
        {sessions.map(([sid, changes]) => {
          const active = changes.filter((c) => c.state === "applied" || c.state === "interrupted");
          return (
            <div key={sid} className="glass overflow-hidden">
              <div className="flex flex-wrap items-center justify-between gap-3 border-b border-(--color-line) px-4 py-2.5">
                <span className="text-xs text-(--color-muted)">Sitzung · {new Date(changes[changes.length - 1]!.createdMs).toLocaleString("de-DE")} · {changes.length} Änderung(en)</span>
                {active.length > 1 && <Button size="sm" busy={busy === sid} onClick={() => undoSession(sid, active.length)}>Sitzung rückgängig</Button>}
              </div>
              {changes.map((c) => (
                <div key={c.id} className="flex flex-wrap items-start gap-3 border-b border-(--color-line) px-4 py-3 last:border-0">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2"><span className="font-medium">{c.title}</span><Pill color={STATE[c.state]?.color}>{STATE[c.state]?.label}</Pill></div>
                    <p className="mt-0.5 font-mono text-xs break-all text-(--color-faint)">{c.targetLabel}</p>
                    <p className="mt-0.5 text-xs"><span className="text-(--color-muted)">{c.beforeLabel}</span> → <span className="text-emerald-300">{c.afterLabel}</span></p>
                    {c.error && <p className="mt-1 text-xs text-amber-200">{c.error}</p>}
                  </div>
                  {(c.state === "applied" || c.state === "interrupted") && <Button size="sm" icon={<RotateCcw size={12} />} busy={busy === c.id} onClick={() => undo(c)}>Rückgängig</Button>}
                </div>
              ))}
            </div>
          );
        })}
      </div>
      {filter === "all" && (data?.length ?? 0) > 0 && <Button variant="subtle" onClick={clear}>Abgeschlossene Einträge aus dem Protokoll entfernen</Button>}
      <InfoNote>Geschützt: Windows Defender, Firewall, Sicherheitsfunktionen und Systemdienste werden von WRATH nie verändert.</InfoNote>
    </div>
  );
}
