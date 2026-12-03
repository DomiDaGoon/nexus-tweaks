import { useMemo, useState } from "react";
import { Gauge, Play, Trash2 } from "lucide-react";
import { api, type BenchRun } from "../lib/ipc";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, InfoNote, PageHeader, Pill, Spinner } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const KINDS = [
  { id: "system", label: "Systemlast", desc: "CPU-, RAM-, GPU-Last und Netzwerklatenz über die gewählte Dauer. Ideal: einmal im Leerlauf, einmal während derselben Spielszene." },
  { id: "cpu", label: "CPU-Rechentest", desc: "Feste Rechenlast auf einem und allen Threads. Zeigt z. B. den Effekt eines Energieschema-Wechsels." },
  { id: "memory", label: "Speicherdurchsatz", desc: "Kopiert einen 256-MB-Puffer mehrfach und misst GB/s." },
] as const;

const fmt = (v: number | null, unit: string) => (v == null ? "–" : `${v.toFixed(unit === "%" || unit === "ms" ? 1 : 2)} ${unit}`);

export function Benchmark() {
  const fb = useFeedback();
  const runs = useLoad(() => api.listBenchmarks());
  const [kind, setKind] = useState<"system" | "cpu" | "memory">("system");
  const [secs, setSecs] = useState(30);
  const [label, setLabel] = useState("Vorher");
  const [running, setRunning] = useState(false);
  const [a, setA] = useState<string>("");
  const [b, setB] = useState<string>("");

  const run = async () => {
    setRunning(true);
    const r = await fb.run(() => api.runBenchmark(kind, secs, label), `Messung „${label}“ abgeschlossen.`);
    if (r) {
      const list = await api.listBenchmarks();
      runs.set(list);
      if (!a) setA(r.id); else setB(r.id);
      if (label === "Vorher") setLabel("Nachher");
    }
    setRunning(false);
  };
  const del = async (id: string) => {
    const r = await fb.run(() => api.deleteBenchmark(id));
    if (r) runs.set(r);
  };

  const ra = runs.data?.find((r) => r.id === a) ?? null;
  const rb = runs.data?.find((r) => r.id === b) ?? null;

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Benchmark & Performance" subtitle="Echte Messungen mit Ø, Min/Max, Schwankung und Vorher/Nachher-Vergleich." icon={<Gauge size={20} />} />
      <Card title="Neue Messung">
        <div className="grid gap-3 md:grid-cols-3">
          {KINDS.map((k) => (
            <button key={k.id} onClick={() => setKind(k.id)} className={`rounded-xl border p-3 text-left transition-colors ${kind === k.id ? "border-violet-400/40 bg-violet-500/10" : "border-(--color-line) hover:bg-white/[0.03]"}`}>
              <p className="font-semibold">{k.label}</p>
              <p className="mt-1 text-xs text-(--color-muted)">{k.desc}</p>
            </button>
          ))}
        </div>
        <div className="mt-4 flex flex-wrap items-center gap-3">
          <input value={label} onChange={(e) => setLabel(e.target.value)} placeholder="Bezeichnung" className="h-9 w-52 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none" />
          {kind === "system" && (
            <select value={secs} onChange={(e) => setSecs(Number(e.target.value))} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm">
              {[15, 30, 60, 120].map((s) => <option key={s} value={s}>{s} Sekunden</option>)}
            </select>
          )}
          <Button variant="primary" icon={<Play size={14} />} busy={running} disabled={!label.trim()} onClick={run}>Messung starten</Button>
          {running && <span className="text-sm text-(--color-muted)">Läuft… {kind === "system" ? `ca. ${secs} s` : "einige Sekunden"} – bitte nichts anderes starten.</span>}
        </div>
      </Card>

      <Card title="Vorher-Nachher-Vergleich">
        <div className="mb-4 grid gap-3 md:grid-cols-2">
          <RunSelect label="Vorher" value={a} onChange={setA} runs={runs.data ?? []} />
          <RunSelect label="Nachher" value={b} onChange={setB} runs={runs.data ?? []} />
        </div>
        {ra && rb ? <Compare a={ra} b={rb} /> : <p className="text-sm text-(--color-faint)">Zwei Messungen desselben Typs auswählen.</p>}
      </Card>

      <Card title="Alle Messungen">
        {runs.loading && !runs.data ? <Spinner /> : !runs.data?.length ? <Empty>Noch keine Messungen.</Empty> : (
          <div className="space-y-2">
            {runs.data.map((r) => (
              <details key={r.id} className="rounded-xl border border-(--color-line) p-3">
                <summary className="flex cursor-pointer items-center justify-between gap-3 text-sm">
                  <span><b>{r.label}</b> <span className="text-(--color-faint)">· {KINDS.find((k) => k.id === r.kind)?.label} · {new Date(r.createdMs).toLocaleString("de-DE")} · {r.powerPlan ?? "?"}</span></span>
                  <button onClick={(e) => { e.preventDefault(); void del(r.id); }} className="text-(--color-faint) hover:text-red-300"><Trash2 size={14} /></button>
                </summary>
                <table className="mt-3 w-full text-sm">
                  <thead><tr className="text-left text-xs text-(--color-muted)"><th>Messwert</th><th>Ø</th><th>Min</th><th>Max</th><th>Schwankung (σ)</th><th>n</th></tr></thead>
                  <tbody>{r.metrics.map((m) => (
                    <tr key={m.key} className="border-t border-(--color-line)"><td className="py-1.5">{m.label}</td><td>{fmt(m.avg, m.unit)}</td><td>{fmt(m.min, m.unit)}</td><td>{fmt(m.max, m.unit)}</td><td>{fmt(m.stddev, m.unit)}</td><td>{m.samples}</td></tr>
                  ))}</tbody>
                </table>
                {r.background.length > 0 && <p className="mt-2 text-xs text-(--color-faint)">Hintergrundlast: {r.background.map(([n, c]) => `${n} ${c.toFixed(1)} %`).join(", ")}</p>}
              </details>
            ))}
          </div>
        )}
      </Card>
      <InfoNote>
        <b>FPS & Frametimes:</b> NEXUS misst keine FPS, weil dafür ein Frame-Capture-Tool nötig ist. Für echte Frametimes und 1 %-Lows eignet sich PresentMon (Intel, Open Source) oder das Overlay deines Grafiktreibers.
        <button className="ml-1 text-violet-300 underline" onClick={() => api.openExternal("tool:presentmon")}>PresentMon öffnen</button>
      </InfoNote>
    </div>
  );
}

function RunSelect({ label, value, onChange, runs }: { label: string; value: string; onChange: (v: string) => void; runs: BenchRun[] }) {
  return (
    <label className="text-sm text-(--color-muted)">{label}
      <select value={value} onChange={(e) => onChange(e.target.value)} className="mt-1 block h-9 w-full rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white">
        <option value="">– auswählen –</option>
        {runs.map((r) => <option key={r.id} value={r.id}>{r.label} · {KINDS.find((k) => k.id === r.kind)?.label} · {new Date(r.createdMs).toLocaleString("de-DE")}</option>)}
      </select>
    </label>
  );
}

function Compare({ a, b }: { a: BenchRun; b: BenchRun }) {
  const rows = useMemo(() => a.metrics.map((ma) => ({ ma, mb: b.metrics.find((x) => x.key === ma.key) })).filter((r) => r.mb), [a, b]);
  if (a.kind !== b.kind) return <InfoNote tone="warn">Die Messungen haben unterschiedliche Typen und sind nicht vergleichbar.</InfoNote>;
  return (
    <>
      <table className="w-full text-sm">
        <thead><tr className="text-left text-xs text-(--color-muted)"><th className="py-1">Messwert</th><th>{a.label}</th><th>{b.label}</th><th>Veränderung</th><th>Bewertung</th></tr></thead>
        <tbody>
          {rows.map(({ ma, mb }) => {
            const change = ma.avg != null && mb!.avg != null && ma.avg !== 0 ? ((mb!.avg - ma.avg) / Math.abs(ma.avg)) * 100 : null;
            const noise = ma.stddev != null && mb!.stddev != null && ma.avg != null && mb!.avg != null && Math.abs(mb!.avg - ma.avg) < Math.max(ma.stddev, mb!.stddev);
            const better = change != null && (ma.higherIsBetter ? change > 0 : change < 0);
            return (
              <tr key={ma.key} className="border-t border-(--color-line)">
                <td className="py-2">{ma.label}</td>
                <td>{fmt(ma.avg, ma.unit)}</td>
                <td>{fmt(mb!.avg, mb!.unit)}</td>
                <td className="tabular-nums">{change == null ? "–" : `${change > 0 ? "+" : ""}${change.toFixed(1)} %`}</td>
                <td>{change == null ? "–" : noise ? <Pill>Innerhalb Messschwankung</Pill> : better ? <Pill color="green">Besser</Pill> : <Pill color="red">Schlechter</Pill>}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="mt-3 text-xs text-(--color-faint)">
        „Innerhalb Messschwankung“: Der Unterschied ist kleiner als die Standardabweichung – kein belastbarer Effekt.
        {a.kind === "system" && " Systemlast-Messungen sind nur vergleichbar, wenn dieselbe Spielszene bzw. dieselbe Situation gemessen wurde."}
        {a.powerPlan !== b.powerPlan && ` Energieschema: ${a.powerPlan} → ${b.powerPlan}.`}
      </p>
    </>
  );
}
