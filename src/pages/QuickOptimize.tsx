import { locale, t } from "../lib/i18n";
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
      title: t("Activate {p}?", { p: name }),
      body: (
        <>
          <p className="mb-2">{t("The following settings are checked and changed if they differ:")}</p>
          <ul className="mb-3 list-disc space-y-0.5 pl-5">{changes.map((c) => <li key={c}>{t(c)}</li>)}</ul>
          <p>{t("Every old value is backed up first. “Stop Gaming Mode” restores everything.")}</p>
        </>
      ),
      confirmLabel: t("Activate"),
    });
    if (!ok) return;
    setBusy(id);
    const r = await fb.run(() => api.applyProfile(id), (r) => t("{p} active – {n} changes.", { p: name, n: r.applied.length }));
    if (r) setReport(r);
    await reloadSettings();
    setBusy(null);
  };

  const stop = async () => {
    setBusy("stop");
    await fb.run(() => api.stopGamingMode(), (r) => t("Gaming Mode stopped – {n} changes reverted.", { n: r.ok.length }) + (r.failed.length ? " " + t("{n} failed (see Restore Center).", { n: r.failed.length }) : ""));
    setReport(null);
    await reloadSettings();
    setBusy(null);
  };

  const defaults = async () => {
    const ok = await fb.confirm({
      title: t("Revert all WRATH changes?"),
      body: t("Every still-active change made by WRATH is reset to the backed-up original value (Windows default). Settings you changed outside WRATH are not touched."),
      confirmLabel: t("Revert everything"),
      danger: true,
    });
    if (!ok) return;
    setBusy("defaults");
    await fb.run(() => api.restoreDefaults(), (r) => t("{n} changes reverted.", { n: r.ok.length }) + (r.failed.length ? " " + t("{n} failed.", { n: r.failed.length }) : ""));
    await reloadSettings();
    setBusy(null);
  };

  const saveCustom = async () => {
    const r = await fb.run(() => api.setCustomProfile([...draft]), t("Custom Profile saved."));
    if (r) {
      profiles.set(r);
      setEditCustom(false);
      await reloadSettings();
    }
  };

  return (
    <div className="mx-auto max-w-6xl">
      <PageHeader title="Quick Optimize" subtitle={t("One click – fully documented and reversible.")} icon={<Sparkles size={20} />} />

      {session && (
        <div className="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-violet-400/30 bg-violet-500/10 p-4">
          <div>
            <p className="font-semibold">{t("{p} is active.", { p: PROFILE_NAMES[session.profileId] ?? session.profileId }).replace(/\.$/, "")}{session.auto && session.game ? " " + t("(automatically for {g})", { g: session.game }) : ""}</p>
            <p className="text-sm text-(--color-muted)">{t("Since {time}. Stopping reverts all changes of this session.", { time: new Date(session.startedMs).toLocaleTimeString(locale) })}</p>
          </div>
          <Button variant="danger" icon={<Square size={14} />} busy={busy === "stop"} onClick={stop}>{t("Stop Gaming Mode")}</Button>
        </div>
      )}

      {report && <Card className="mb-4" title={t("Result")}><ReportView report={report} /></Card>}
      {profiles.error && <ErrorNote message={profiles.error} />}
      {profiles.loading && !profiles.data && <Spinner />}

      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        {profiles.data?.map((p) => (
          <Card key={p.id} title={t(p.name)} icon={<Power size={14} />}
            action={session?.profileId === p.id ? <Pill color="green">{t("Active")}</Pill> : p.id === "gaming" ? <Pill color="violet">{t("Recommended")}</Pill> : undefined}>
            <p className="mb-3 text-sm text-(--color-muted)">{t(p.description)}</p>
            {p.changes.length > 0 ? (
              <ul className="mb-4 space-y-1 text-xs text-(--color-faint)">{p.changes.map((c) => <li key={c}>• {t(c)}</li>)}</ul>
            ) : <p className="mb-4 text-xs text-(--color-faint)">{t("No tweaks selected yet.")}</p>}
            <div className="flex flex-wrap gap-2">
              <Button variant="primary" disabled={!!session || p.changes.length === 0} busy={busy === p.id}
                title={session ? t("Stop the active Gaming Mode first") : undefined}
                onClick={() => apply(p.id, t(p.name), p.changes)}>
                {p.id === "gaming" ? "APPLY GAMING MODE" : t("Activate")}
              </Button>
              {p.id === "custom" && (
                <Button onClick={() => { setDraft(new Set(p.tweaks)); setEditCustom(true); }}>{t("Edit")}</Button>
              )}
            </div>
          </Card>
        ))}
        <Card title="Default Windows" icon={<RotateCcw size={14} />}>
          <p className="mb-4 text-sm text-(--color-muted)">{t("Resets all still-active changes made by WRATH to the backed-up original values.")}</p>
          <Button variant="danger" busy={busy === "defaults"} onClick={defaults}>{t("Revert everything")}</Button>
        </Card>
      </div>

      {editCustom && (
        <Card className="mt-4" title={t("Edit Custom Profile")}
          action={<div className="flex gap-2"><Button onClick={() => setEditCustom(false)}>{t("Cancel")}</Button><Button variant="primary" onClick={saveCustom}>{t("Save")} ({draft.size})</Button></div>}>
          <InfoNote>{t("Tweaks that need admin rights trigger a Windows confirmation (UAC) when activated and are skipped when a game starts automatically.")}</InfoNote>
          <div className="mt-3 grid gap-2 md:grid-cols-2">
            {tweaks.data?.map((tw) => (
              <label key={tw.id} className="flex cursor-pointer items-start gap-3 rounded-lg border border-(--color-line) p-3 hover:bg-white/[0.03]">
                <input type="checkbox" className="mt-1 h-4 w-4 accent-violet-500" checked={draft.has(tw.id)}
                  onChange={() => setDraft((d) => { const n = new Set(d); n.has(tw.id) ? n.delete(tw.id) : n.add(tw.id); return n; })} />
                <span>
                  <span className="text-sm font-medium">{t(tw.name)}</span>
                  {tw.needsAdmin && <span className="ml-2"><Pill color="amber">Admin</Pill></span>}
                  <span className="block text-xs text-(--color-faint)">{t(tw.description)}</span>
                </span>
              </label>
            ))}
          </div>
        </Card>
      )}
    </div>
  );
}
