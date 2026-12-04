import { useEffect, useMemo, useState } from "react";
import { AlertTriangle, ExternalLink, FileCog, Flame, History, RefreshCw, RotateCcw, Unlock, Zap } from "lucide-react";
import { api, type FnReport, type FnSetting } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { bytes } from "../lib/format";
import { Button, Card, ErrorNote, InfoNote, PageHeader, Pill, Spinner } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const LEVEL = ["Niedrig", "Mittel", "Hoch", "Episch", "Kinoreif"];

function label(s: FnSetting, v: number | null): string {
  if (v == null) return "–";
  switch (s.kind) {
    case "level": return LEVEL[v] ?? String(v);
    case "percent": return `${Math.round(v)} %`;
    case "bool": return v ? "An" : "Aus";
    case "fps": return v === 0 ? "Unbegrenzt" : `${Math.round(v)} FPS`;
  }
}

function options(s: FnSetting): number[] {
  switch (s.kind) {
    case "level": return [0, 1, 2, 3, 4];
    case "percent": return [50, 60, 67, 75, 85, 100];
    case "bool": return [0, 1];
    case "fps": return [0, 60, 120, 144, 165, 240, 360];
  }
}

export function FortnitePotato() {
  const { navigate } = useApp();
  const fb = useFeedback();
  const st = useLoad(() => api.fortniteStatus());
  const [profile, setProfile] = useState<string>("potato");
  const [targets, setTargets] = useState<Record<string, number>>({});
  const [chosen, setChosen] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<FnReport | null>(null);
  const data = st.data;

  // Profil → Zielwerte und Auswahl vorbelegen
  useEffect(() => {
    if (!data) return;
    if (profile === "custom") {
      const t: Record<string, number> = {};
      data.settings.forEach((s) => { if (s.value != null) t[s.id] = s.value; });
      setTargets(t);
      setChosen(new Set());
      return;
    }
    const p = data.profiles.find((x) => x.id === profile);
    if (!p) return;
    const t = Object.fromEntries(p.values);
    setTargets(t);
    setChosen(new Set(data.settings.filter((s) => s.present && t[s.id] != null && t[s.id] !== s.value).map((s) => s.id)));
  }, [profile, data]);

  const changes = useMemo(() => (data?.settings ?? []).filter((s) => chosen.has(s.id) && targets[s.id] != null), [data, chosen, targets]);

  const apply = async () => {
    if (!data) return;
    const ok = await fb.confirm({
      title: `${changes.length} Fortnite-Einstellungen ändern?`,
      body: (
        <>
          <ul className="mb-3 space-y-0.5">{changes.map((s) => <li key={s.id}>• {s.label}: {label(s, s.value)} → <b className="text-white">{label(s, targets[s.id] ?? null)}</b></li>)}</ul>
          Vorher wird die komplette GameUserSettings.ini gesichert. Jede Änderung erscheint zusätzlich einzeln im Restore Center. Fortnite muss geschlossen sein.
        </>
      ),
      confirmLabel: "Anwenden",
    });
    if (!ok) return;
    setBusy(true);
    const r = await fb.run(() => api.fortniteApply(changes.map((s) => [s.id, targets[s.id]!] as [string, number])), (r) => `${r.applied.length} Einstellungen geändert.`);
    if (r) setReport(r);
    await st.reload();
    setBusy(false);
  };

  const restore = async (id: string, created: number) => {
    const ok = await fb.confirm({ title: "Sicherung wiederherstellen?", body: `Die GameUserSettings.ini vom ${new Date(created).toLocaleString("de-DE")} wird zurückgespielt. Der aktuelle Stand wird vorher gesichert.`, confirmLabel: "Wiederherstellen" });
    if (!ok) return;
    const r = await fb.run(() => api.fortniteRestoreBackup(id), "Sicherung wiederhergestellt.");
    if (r) st.set(r);
  };

  const unlock = async () => {
    const r = await fb.run(() => api.fortniteClearReadOnly(), "Schreibschutz entfernt.");
    if (r) st.set(r);
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Fortnite Potato Graphics" subtitle="Weniger Grafiklast für höhere, stabilere Bildraten – nur über die offiziell vorgesehene GameUserSettings.ini." icon={<Flame size={20} />}
        action={<Button size="sm" icon={<RefreshCw size={12} />} onClick={st.reload}>Neu einlesen</Button>} />

      {st.error && <ErrorNote message={st.error} />}
      {st.loading && !data && <Spinner label="Lese Fortnite-Konfiguration…" />}

      {data && (
        <>
          <Card title="Konfigurationsdatei" icon={<FileCog size={14} />}>
            <p className="font-mono text-xs break-all text-(--color-muted)">{data.path ?? "–"}</p>
            <div className="mt-2 flex flex-wrap gap-2">
              {data.found ? <Pill color="green">Gefunden</Pill> : <Pill color="red">Nicht gefunden</Pill>}
              {data.readOnly && <Pill color="amber">Schreibgeschützt</Pill>}
              {data.running ? <Pill color="amber">Fortnite läuft</Pill> : <Pill>Fortnite geschlossen</Pill>}
            </div>
            {!data.found && <div className="mt-3"><InfoNote tone="warn">Starte Fortnite einmal, ändere eine beliebige Grafikeinstellung und schließe das Spiel – dann legt Fortnite die Datei an.</InfoNote></div>}
            {data.readOnly && (
              <div className="mt-3 flex flex-wrap items-center gap-3">
                <InfoNote tone="warn">Die Datei ist schreibgeschützt. Laut Epic verhindert das u. a., dass sich der Performance Mode ändern lässt.</InfoNote>
                <Button size="sm" icon={<Unlock size={12} />} onClick={unlock}>Schreibschutz entfernen</Button>
              </div>
            )}
            {data.running && <div className="mt-3"><InfoNote tone="warn">Schließe Fortnite vor dem Anwenden – das Spiel überschreibt die Datei sonst beim Beenden.</InfoNote></div>}
          </Card>

          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-5">
            {[...data.profiles, { id: "custom", name: "Custom", description: "Jede Einstellung selbst wählen.", hardware: "Für alle, die genau wissen, was sie wollen.", values: [] }].map((p) => (
              <button key={p.id} onClick={() => setProfile(p.id)}
                className={`glass p-4 text-left transition-colors ${profile === p.id ? "border-violet-400/50 bg-violet-500/10" : "hover:bg-white/[0.03]"}`}>
                <p className="font-semibold">{p.name}</p>
                <p className="mt-1 text-xs text-(--color-muted)">{p.description}</p>
                <p className="mt-2 text-[11px] text-(--color-faint)">Kann helfen bei: {p.hardware}</p>
              </button>
            ))}
          </div>

          <Card title="Vorschau – was geändert wird">
            <div className="divide-y divide-(--color-line)">
              {data.settings.map((s) => {
                const target = targets[s.id];
                const differs = target != null && target !== s.value;
                return (
                  <div key={s.id} className={`flex flex-wrap items-center gap-3 py-2.5 ${s.present ? "" : "opacity-45"}`}>
                    <input type="checkbox" disabled={!s.present || target == null} checked={chosen.has(s.id)} className="h-4 w-4 accent-violet-500"
                      onChange={() => setChosen((c) => { const n = new Set(c); n.has(s.id) ? n.delete(s.id) : n.add(s.id); return n; })} />
                    <div className="min-w-52 flex-1">
                      <p className="text-sm font-medium" title={s.help}>{s.label}</p>
                      <p className="text-xs text-(--color-faint)">{s.present ? s.help : "In deiner Datei nicht vorhanden – wird nicht verändert."}</p>
                    </div>
                    <span className="w-28 text-right text-sm text-(--color-muted)">{label(s, s.value)}</span>
                    <span className="text-(--color-faint)">→</span>
                    {profile === "custom" && s.present ? (
                      <select value={target ?? ""} onChange={(e) => { setTargets({ ...targets, [s.id]: Number(e.target.value) }); setChosen((c) => new Set(c).add(s.id)); }}
                        className="h-8 w-32 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-2 text-sm">
                        {options(s).map((o) => <option key={o} value={o}>{label(s, o)}</option>)}
                      </select>
                    ) : (
                      <span className={`w-32 text-sm font-semibold ${differs ? "text-emerald-300" : "text-(--color-faint)"}`}>{target != null ? label(s, target) : "unverändert"}</span>
                    )}
                  </div>
                );
              })}
            </div>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
              <span className="text-sm text-(--color-muted)">{changes.length} Änderungen ausgewählt</span>
              <Button variant="primary" icon={<Zap size={14} />} busy={busy} disabled={changes.length === 0 || !data.found || data.readOnly || data.running} onClick={apply}>Anwenden</Button>
            </div>
            {report && (
              <div className="mt-3 space-y-1 text-sm">
                {report.applied.length > 0 && <p><b className="text-emerald-300">Geändert:</b> {report.applied.join(", ")}</p>}
                {report.unchanged.length > 0 && <p className="text-(--color-muted)">Bereits so eingestellt: {report.unchanged.join(", ")}</p>}
                {report.skipped.length > 0 && <p className="text-(--color-muted)">Nicht vorhanden: {report.skipped.join(", ")}</p>}
                {report.failed.map(([n, e]) => <p key={n} className="text-red-300">{n}: {e}</p>)}
                <Button size="sm" variant="subtle" onClick={() => navigate("restore")}>Im Restore Center ansehen</Button>
              </div>
            )}
          </Card>

          <div className="grid gap-4 lg:grid-cols-2">
            <Card title="Offiziell im Spiel/Launcher einstellen">
              <ol className="list-decimal space-y-2 pl-5 text-sm text-(--color-muted)">
                <li><b className="text-white">Render-Modus „Performance“:</b> Fortnite → Einstellungen → Grafik → Render-Modus → „Performance – geringere grafische Wiedergabetreue“ → Spiel neu starten. Wird er nicht gespeichert, im Epic Launcher bei Fortnite als zusätzliches Befehlszeilenargument <code className="rounded bg-black/40 px-1">-d3d12 -FeatureLevelEs31</code> eintragen.</li>
                <li><b className="text-white">Hochauflösende Texturen entfernen</b> (im Performance-Modus nicht nötig, spart Speicher): Epic Launcher → Bibliothek → ⋯ bei Fortnite → Optionen → Haken bei „Use High Resolution Textures“ entfernen.</li>
                <li><b className="text-white">V-Sync aus</b> und ein <b className="text-white">FPS-Limit</b> knapp unter deiner stabilen Bildrate.</li>
              </ol>
              <div className="mt-3 flex flex-wrap gap-2">
                <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal("help:fortnite-fps")}>Epic: Niedrige FPS beheben</Button>
                <Button size="sm" icon={<ExternalLink size={12} />} onClick={() => api.openExternal("help:fortnite-rendering")}>Epic: Render-Modus speichern</Button>
              </div>
            </Card>
            <Card title="Sicherungen" icon={<History size={14} />}>
              {data.backups.length === 0 ? <p className="text-sm text-(--color-faint)">Noch keine Sicherung – wird beim ersten Anwenden automatisch angelegt.</p> : (
                <ul className="space-y-1.5">
                  {data.backups.slice(0, 10).map((b) => (
                    <li key={b.id} className="flex items-center justify-between gap-3 text-sm">
                      <span>{new Date(b.createdMs).toLocaleString("de-DE")} <span className="text-xs text-(--color-faint)">· {bytes(b.bytes)}</span></span>
                      <Button size="sm" icon={<RotateCcw size={12} />} disabled={data.running} onClick={() => restore(b.id, b.createdMs)}>Wiederherstellen</Button>
                    </li>
                  ))}
                </ul>
              )}
            </Card>
          </div>

          <InfoNote>
            <AlertTriangle size={14} className="mr-1 inline" />
            Keine festen FPS-Versprechen: Wie viel ein Profil bringt, hängt von CPU, GPU und Szene ab. Miss vorher und nachher im Benchmark-Modul oder mit dem FPS-Zähler von Fortnite.
            WRATH ändert keine Spieldateien und keine Anti-Cheat-Komponenten.
          </InfoNote>
        </>
      )}
    </div>
  );
}
