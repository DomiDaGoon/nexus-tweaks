import { locale, t } from "../lib/i18n";
import { useMemo, useState } from "react";
import { Download, History, LifeBuoy, RotateCcw, Upload } from "lucide-react";
import { api, type ChangeRecord } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Tabs } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const STATE: Record<string, { label: string; color: string }> = {
  applied: { label: t("Active"), color: "green" },
  reverted: { label: t("Undone"), color: "gray" },
  failed: { label: t("Failed"), color: "red" },
  interrupted: { label: t("Interrupted"), color: "amber" },
  pending: { label: t("Running"), color: "cyan" },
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
    const r = await fb.run(() => api.undoChange(c.id), t("“{n}” undone.", { n: t(c.title) }));
    if (r) set(r);
    setBusy(null);
  };
  const undoSession = async (id: string, n: number) => {
    const ok = await fb.confirm({ title: t("Undo {n} changes of this session?", { n }), body: t("All still-active changes of this session are reset to their backed-up values in reverse order."), confirmLabel: t("Undo") });
    if (!ok) return;
    setBusy(id);
    await fb.run(() => api.undoSession(id), (r) => t("{n} changes reverted.", { n: r.ok.length }) + (r.failed.length ? " " + t("{n} failed.", { n: r.failed.length }) : ""));
    await reload();
    await reloadSettings();
    setBusy(null);
  };
  const undoAll = async () => {
    const ok = await fb.confirm({ title: t("Undo all {n} active changes?", { n: activeCount }), body: t("Resets everything WRATH changed to the backed-up original values."), confirmLabel: t("Undo everything"), danger: true });
    if (!ok) return;
    setBusy("all");
    await fb.run(() => api.restoreDefaults(), (r) => t("{n} changes reverted.", { n: r.ok.length }) + (r.failed.length ? " " + t("{n} failed.", { n: r.failed.length }) : ""));
    await reload();
    await reloadSettings();
    setBusy(null);
  };
  const restorePoint = async () => {
    setBusy("rp");
    await fb.run(() => api.createRestorePoint(), t("Restore point requested. Note: by default Windows creates at most one point per 24 hours."));
    setBusy(null);
  };
  const importProfile = async () => {
    const s = await fb.run(() => api.importProfile());
    if (s) {
      setSettings(s);
      fb.toast("success", t("Profile imported (Custom Profile, favourites, game assignments)."));
    }
  };
  const clear = async () => {
    const n = await fb.run(() => api.clearHistory(), (n) => t("{n} completed entries removed.", { n }));
    if (n != null) await reload();
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Restore Center" subtitle={t("Every change is backed up first, verified afterwards and can be undone individually.")} icon={<History size={20} />} />

      <div className="grid gap-4 md:grid-cols-3">
        <Card title={t("Revert everything")} icon={<RotateCcw size={14} />}>
          <p className="mb-3 text-sm text-(--color-muted)">{t("{n} active changes by WRATH.", { n: activeCount })}</p>
          <Button variant="danger" disabled={activeCount === 0} busy={busy === "all"} onClick={undoAll}>{t("Undo all")}</Button>
        </Card>
        <Card title={t("Windows restore point")} icon={<LifeBuoy size={14} />}>
          <p className="mb-3 text-sm text-(--color-muted)">{t("Extra safety via Windows System Restore (UAC, System Protection must be on).")}</p>
          <div className="flex flex-wrap gap-2">
            <Button busy={busy === "rp"} onClick={restorePoint}>{t("Create point")}</Button>
            <Button variant="subtle" onClick={() => api.openExternal("control:sysprotect")}>{t("System Protection")}</Button>
          </div>
        </Card>
        <Card title="Export & Import" icon={<Download size={14} />}>
          <div className="flex flex-wrap gap-2">
            <Button size="sm" icon={<Download size={12} />} onClick={() => fb.run(() => api.exportData("journal"), (p) => t("Saved: {p}", { p }))}>{t("Export log")}</Button>
            <Button size="sm" icon={<Download size={12} />} onClick={() => fb.run(() => api.exportData("profile"), (p) => t("Saved: {p}", { p }))}>{t("Export profile")}</Button>
            <Button size="sm" icon={<Upload size={12} />} onClick={importProfile}>{t("Import profile")}</Button>
          </div>
          <p className="mt-2 text-xs text-(--color-faint)">{t("Exports are saved to the Downloads folder.")}</p>
        </Card>
      </div>

      <Tabs tabs={[{ id: "active", label: t("Active changes"), count: activeCount }, { id: "all", label: t("Complete change log"), count: data?.length }]} active={filter} onChange={setFilter} />
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner />}
      {data && sessions.length === 0 && <Empty>{filter === "active" ? t("No active changes – your system is in its original state (as far as WRATH is concerned).") : t("No entries yet.")}</Empty>}

      <div className="space-y-3">
        {sessions.map(([sid, changes]) => {
          const active = changes.filter((c) => c.state === "applied" || c.state === "interrupted");
          return (
            <div key={sid} className="glass overflow-hidden">
              <div className="flex flex-wrap items-center justify-between gap-3 border-b border-(--color-line) px-4 py-2.5">
                <span className="text-xs text-(--color-muted)">{t("Session")} · {new Date(changes[changes.length - 1]!.createdMs).toLocaleString(locale)} · {t("{n} change(s)", { n: changes.length })}</span>
                {active.length > 1 && <Button size="sm" busy={busy === sid} onClick={() => undoSession(sid, active.length)}>{t("Undo session")}</Button>}
              </div>
              {changes.map((c) => (
                <div key={c.id} className="flex flex-wrap items-start gap-3 border-b border-(--color-line) px-4 py-3 last:border-0">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2"><span className="font-medium">{t(c.title)}</span><Pill color={STATE[c.state]?.color}>{STATE[c.state]?.label}</Pill></div>
                    <p className="mt-0.5 font-mono text-xs break-all text-(--color-faint)">{t(c.targetLabel)}</p>
                    <p className="mt-0.5 text-xs"><span className="text-(--color-muted)">{t(c.beforeLabel)}</span> → <span className="text-emerald-300">{t(c.afterLabel)}</span></p>
                    {c.error && <p className="mt-1 text-xs text-amber-200">{t(c.error)}</p>}
                  </div>
                  {(c.state === "applied" || c.state === "interrupted") && <Button size="sm" icon={<RotateCcw size={12} />} busy={busy === c.id} onClick={() => undo(c)}>{t("Undo")}</Button>}
                </div>
              ))}
            </div>
          );
        })}
      </div>
      {filter === "all" && (data?.length ?? 0) > 0 && <Button variant="subtle" onClick={clear}>{t("Remove completed entries from the log")}</Button>}
      <InfoNote>{t("Protected: Windows Defender, firewall, security features and system services are never changed by WRATH.")}</InfoNote>
    </div>
  );
}
