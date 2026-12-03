import { useState } from "react";
import { FileSearch, FolderOpen, ScanSearch, Trash2 } from "lucide-react";
import { api, type CleanCategory, type LargeFiles, type ScanResult } from "../lib/ipc";
import { bytes } from "../lib/format";
import { useApp } from "../lib/app-context";
import { Button, Card, Empty, InfoNote, Meter, PageHeader, Spinner, Tabs } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

export function Cleaner() {
  const [tab, setTab] = useState<"clean" | "large" | "drives">("clean");
  return (
    <div className="mx-auto max-w-6xl">
      <PageHeader title="Cleaner & Storage Analyzer" subtitle="Vor jeder Löschung siehst du genau, welche Dateien betroffen sind." icon={<Trash2 size={20} />} />
      <Tabs tabs={[{ id: "clean", label: "Bereinigen" }, { id: "large", label: "Große Dateien" }, { id: "drives", label: "Laufwerke" }]} active={tab} onChange={setTab} />
      {tab === "clean" && <Clean />}
      {tab === "large" && <Large />}
      {tab === "drives" && <Drives />}
    </div>
  );
}

function Clean() {
  const fb = useFeedback();
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [sel, setSel] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState<"scan" | "clean" | null>(null);
  const [open, setOpen] = useState<CleanCategory | null>(null);

  const doScan = async () => {
    setBusy("scan");
    const r = await fb.run(() => api.cleanerScan());
    if (r) {
      setScan(r);
      setSel(new Set(r.categories.filter((c) => c.fileCount > 0 && (c.id === "user_temp" || c.id === "windows_temp" || c.id === "crash_dumps" || c.id === "wer")).map((c) => c.id)));
    }
    setBusy(null);
  };
  const selBytes = scan?.categories.filter((c) => sel.has(c.id)).reduce((s, c) => s + c.totalBytes, 0) ?? 0;
  const selFiles = scan?.categories.filter((c) => sel.has(c.id)).reduce((s, c) => s + c.fileCount, 0) ?? 0;

  const clean = async () => {
    if (!scan) return;
    const cats = scan.categories.filter((c) => sel.has(c.id));
    const ok = await fb.confirm({
      title: `${selFiles} Dateien endgültig löschen?`,
      body: (
        <>
          <p className="mb-2">Voraussichtlich frei: <b className="text-white">{bytes(selBytes)}</b>. Die Dateien werden nicht in den Papierkorb verschoben.</p>
          <ul className="list-disc space-y-1 pl-5">{cats.map((c) => <li key={c.id}>{c.name}: {c.fileCount} Dateien ({bytes(c.totalBytes)}) – {c.roots.join(", ")}</li>)}</ul>
          <p className="mt-2">Gesperrte Dateien (in Benutzung) werden übersprungen.</p>
        </>
      ),
      confirmLabel: "Endgültig löschen",
      danger: true,
    });
    if (!ok) return;
    setBusy("clean");
    await fb.run(() => api.cleanerClean(scan.scanId, [...sel]), (r) => `${r.deletedFiles} Dateien gelöscht, ${bytes(r.freedBytes)} frei.${r.failed ? ` ${r.failed} übersprungen (in Benutzung).` : ""}`);
    setScan(null);
    setSel(new Set());
    setBusy(null);
  };

  return (
    <div className="space-y-4">
      <InfoNote>Bereinigt werden nur Temp-Dateien, Shader-Caches, Absturzabbilder und Fehlerberichte. Persönliche Dateien, Browserdaten, Cookies und Passwörter werden nie angefasst. Temp-Dateien erst ab 24 Stunden Alter.</InfoNote>
      <Button variant="primary" icon={<ScanSearch size={14} />} busy={busy === "scan"} onClick={doScan}>{scan ? "Erneut analysieren" : "Analysieren"}</Button>
      {busy === "scan" && <Spinner label="Analysiere Ordner…" />}
      {scan && (
        <>
          <div className="glass divide-y divide-(--color-line)">
            {scan.categories.map((c) => (
              <div key={c.id} className="flex flex-wrap items-center gap-4 px-4 py-3">
                <input type="checkbox" disabled={c.fileCount === 0} checked={sel.has(c.id)} className="h-4 w-4 accent-violet-500"
                  onChange={() => setSel((s) => { const n = new Set(s); n.has(c.id) ? n.delete(c.id) : n.add(c.id); return n; })} />
                <div className="min-w-60 flex-1">
                  <p className="font-medium">{c.name}</p>
                  <p className="text-xs text-(--color-faint)">{c.description} <span className="text-amber-200/70">{c.downside}</span></p>
                </div>
                <span className="w-32 text-right text-sm tabular-nums">{bytes(c.totalBytes)}<span className="block text-xs text-(--color-faint)">{c.fileCount} Dateien{c.skipped ? `, ${c.skipped} nicht lesbar` : ""}</span></span>
                <Button size="sm" disabled={c.fileCount === 0} onClick={() => setOpen(c)}>Dateien zeigen</Button>
              </div>
            ))}
          </div>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <span className="text-sm text-(--color-muted)">Ausgewählt: <b className="text-white">{bytes(selBytes)}</b> in {selFiles} Dateien</span>
            <Button variant="danger" icon={<Trash2 size={14} />} disabled={sel.size === 0} busy={busy === "clean"} onClick={clean}>Ausgewählte bereinigen</Button>
          </div>
        </>
      )}
      {open && (
        <Card title={`${open.name} – ${open.fileCount} Dateien`} action={<Button size="sm" onClick={() => setOpen(null)}>Schließen</Button>}>
          <ul className="max-h-96 space-y-1 overflow-y-auto font-mono text-xs">
            {open.preview.map((f) => <li key={f.path} className="flex justify-between gap-3"><span className="truncate" title={f.path}>{f.path}</span><span className="shrink-0 text-(--color-faint)">{bytes(f.bytes)}</span></li>)}
          </ul>
          {open.fileCount > open.preview.length && <p className="mt-2 text-xs text-(--color-faint)">Angezeigt: die {open.preview.length} größten von {open.fileCount} Dateien. Gelöscht werden alle {open.fileCount} gelisteten Dateien in {open.roots.join(", ")}.</p>}
        </Card>
      )}
    </div>
  );
}

function Large() {
  const fb = useFeedback();
  const [min, setMin] = useState(500);
  const [res, setRes] = useState<LargeFiles | null>(null);
  const [busy, setBusy] = useState(false);
  const scan = async () => {
    setBusy(true);
    const r = await fb.run(() => api.findLargeFiles(min));
    if (r) setRes(r);
    setBusy(false);
  };
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <select value={min} onChange={(e) => setMin(Number(e.target.value))} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm">
          {[100, 250, 500, 1000, 5000].map((m) => <option key={m} value={m}>ab {m >= 1000 ? `${m / 1000} GB` : `${m} MB`}</option>)}
        </select>
        <Button variant="primary" icon={<FileSearch size={14} />} busy={busy} onClick={scan}>Benutzerordner durchsuchen</Button>
      </div>
      {busy && <Spinner label="Durchsuche Benutzerordner (max. 25 Sekunden)…" />}
      {res && (
        <Card title={`${res.files.length} große Dateien in ${res.root}`}>
          {res.truncated && <InfoNote tone="warn">Suche nach 25 Sekunden beendet – nicht alle Ordner wurden durchsucht.</InfoNote>}
          {res.files.length === 0 ? <Empty>Keine Dateien über dieser Größe.</Empty> : (
            <ul className="mt-2 space-y-1.5">
              {res.files.map((f) => (
                <li key={f.path} className="flex items-center justify-between gap-3 text-sm">
                  <span className="truncate font-mono text-xs" title={f.path}>{f.path}</span>
                  <span className="flex shrink-0 items-center gap-3"><b className="tabular-nums">{bytes(f.bytes)}</b><button onClick={() => api.revealPath(f.path)} className="text-(--color-faint) hover:text-violet-300" title="Im Explorer zeigen"><FolderOpen size={14} /></button></span>
                </li>
              ))}
            </ul>
          )}
          <p className="mt-3 text-xs text-(--color-faint)">{res.scannedFiles.toLocaleString("de-DE")} Dateien geprüft. Große Dateien werden nur angezeigt – entscheide selbst im Explorer, was weg kann.</p>
        </Card>
      )}
    </div>
  );
}

function Drives() {
  const { system } = useApp();
  if (!system) return <Spinner />;
  return (
    <div className="grid gap-4 md:grid-cols-2">
      {system.disks.map((d) => {
        const used = d.totalBytes - d.availableBytes;
        const p = d.totalBytes ? (used / d.totalBytes) * 100 : null;
        return (
          <Card key={d.mountPoint} title={`${d.mountPoint} · ${d.kind}`}>
            <p className="mb-2 text-2xl font-bold">{bytes(d.availableBytes)} <span className="text-sm font-normal text-(--color-muted)">frei von {bytes(d.totalBytes, 0)}</span></p>
            <Meter value={p} accent={p != null && p > 90 ? "red" : "cyan"} />
            <p className="mt-2 text-xs text-(--color-faint)">{d.fileSystem}{d.removable ? " · Wechseldatenträger" : ""}</p>
          </Card>
        );
      })}
      <Button onClick={() => api.openExternal("settings:storage")}>Windows-Speicheroptimierung öffnen</Button>
    </div>
  );
}
