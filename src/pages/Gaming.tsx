import { useEffect, useMemo, useRef, useState } from "react";
import { Activity, ExternalLink, Gamepad2, Layers, RefreshCw } from "lucide-react";
import { api, type LiveMetrics } from "../lib/ipc";
import type { HistoryPoint } from "../hooks/useLiveMetrics";
import { useLoad } from "../hooks/useLoad";
import { pct } from "../lib/format";
import { useApp } from "../lib/app-context";
import { Button, Card, Empty, InfoNote, Meter, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";

interface Verdict { title: string; color: string; text: string }

function avg(v: Array<number | null>): number | null {
  const f = v.filter((x): x is number => x != null);
  return f.length ? f.reduce((a, b) => a + b, 0) / f.length : null;
}

/** Leitet aus echten Messwerten das wahrscheinliche Limit ab – nur so weit die Daten das tragen. */
function analyze(history: HistoryPoint[], coreMax: number[]): Verdict[] {
  const last = history.slice(-15);
  if (last.length < 5) return [];
  const gpu = avg(last.map((h) => h.gpu));
  const vram = avg(last.map((h) => h.vram));
  const ram = avg(last.map((h) => h.ram));
  const cpu = avg(last.map((h) => h.cpu));
  const core = avg(coreMax.slice(-15));
  const out: Verdict[] = [];
  if (vram != null && vram >= 95) out.push({ title: "VRAM-Limit", color: "red", text: "Der Grafikspeicher ist voll. Texturqualität/Auflösung senken – sonst Nachladeruckler." });
  if (ram != null && ram >= 90) out.push({ title: "Arbeitsspeicher-Limit", color: "red", text: "Der RAM ist fast voll; Windows lagert aus. Hintergrundprogramme schließen (Process Manager)." });
  if (gpu != null && gpu >= 95) {
    out.push({ title: "GPU-Limit", color: "violet", text: "Die Grafikkarte ist voll ausgelastet – das ist im Spiel normal und erwünscht. Mehr FPS nur über Grafikeinstellungen, Upscaling (DLSS/FSR/XeSS) oder Auflösung. Reflex/Anti-Lag senkt hier die Latenz am stärksten." });
  } else if (core != null && core >= 90) {
    out.push({ title: "CPU-Limit (wahrscheinlich)", color: "amber", text: `Mindestens ein CPU-Kern läuft bei ~${core.toFixed(0)} %, während die GPU ${gpu != null ? `nur ~${gpu.toFixed(0)} %` : "nicht messbar"} ausgelastet ist. Hintergrundlast reduzieren, Energieschema „Höchstleistung“, CPU-lastige Optionen (Sichtweite, NPC-Dichte, Physik) senken.` });
  } else if (gpu != null && gpu < 80 && (core ?? cpu ?? 0) < 80) {
    out.push({ title: "Kein Hardware-Limit erkennbar", color: "cyan", text: "Weder CPU noch GPU sind ausgelastet. Typische Ursachen: FPS-Limit, V-Sync, Engine-Grenze oder das Spiel läuft gerade nicht im Vordergrund." });
  }
  if (gpu == null) out.push({ title: "GPU nicht messbar", color: "gray", text: "Ohne GPU-Werte (derzeit nur NVIDIA) kann ein GPU-Limit nicht sicher von anderen Ursachen unterschieden werden." });
  return out;
}

export function Gaming({ latest, history }: { latest: LiveMetrics | null; history: HistoryPoint[] }) {
  const { navigate } = useApp();
  const coreMax = useRef<number[]>([]);
  const [, force] = useState(0);
  useEffect(() => {
    if (latest && latest.cpuPerCore.length) {
      coreMax.current = [...coreMax.current.slice(-59), Math.max(...latest.cpuPerCore)];
      force((x) => x + 1);
    }
  }, [latest]);
  const verdicts = useMemo(() => analyze(history, coreMax.current), [history]);
  const procs = useLoad(() => api.listProcesses());
  const overlays = (procs.data ?? []).filter((p) => p.overlay);
  const uniqueOverlays = [...new Map(overlays.map((o) => [o.overlay, o])).values()];
  const win = useLoad(() => api.getInputInfo());
  const curCore = coreMax.current.at(-1) ?? null;

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Gaming Optimization" subtitle="Starte dein Spiel, lass WRATH im Hintergrund offen und komm nach 15–30 Sekunden zurück." icon={<Gamepad2 size={20} />} />

      <Card title="Live-Limit-Analyse" icon={<Activity size={14} />}>
        <div className="mb-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <MiniMeter label="CPU gesamt" v={latest?.cpuUsage ?? null} />
          <MiniMeter label="Stärkster CPU-Kern" v={curCore} />
          <MiniMeter label="GPU" v={latest?.gpu?.usage ?? null} />
          <MiniMeter label="VRAM" v={latest?.gpu?.vramUsage ?? null} />
        </div>
        {verdicts.length === 0 ? <Spinner label="Sammle Messwerte… (mind. 5 Messungen)" /> : (
          <div className="space-y-2">
            {verdicts.map((v) => (
              <div key={v.title} className="rounded-xl border border-(--color-line) bg-white/[0.02] p-3.5">
                <Pill color={v.color}>{v.title}</Pill>
                <p className="mt-1.5 text-sm text-(--color-muted)">{v.text}</p>
              </div>
            ))}
          </div>
        )}
        <p className="mt-3 text-xs text-(--color-faint)">Grundlage: Durchschnitt der letzten ~15 Messungen. FPS selbst werden nicht gemessen – vergleiche Einstellungen über das Benchmark-Modul oder das FPS-Overlay deines Spiels.</p>
      </Card>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card title="Overlays & Aufnahme-Tools" icon={<Layers size={14} />} action={<Button size="sm" icon={<RefreshCw size={12} />} onClick={procs.reload}>Neu scannen</Button>}>
          {procs.loading && !procs.data ? <Spinner /> : uniqueOverlays.length === 0 ? <Empty>Keine bekannten Overlays aktiv.</Empty> : (
            <ul className="space-y-2">
              {uniqueOverlays.map((o) => (
                <li key={o.pid} className="flex items-center justify-between gap-3 text-sm">
                  <span>{o.overlay}</span>
                  <span className="text-xs text-(--color-faint)">{o.name} · {o.cpu.toFixed(1)} % CPU</span>
                </li>
              ))}
            </ul>
          )}
          <p className="mt-3 text-xs text-(--color-faint)">Overlays haken sich in die Bildausgabe ein. Meist geringer Effekt, aber Ursache für Ruckler oder Anti-Cheat-Konflikte – deaktiviere sie in der jeweiligen App, wenn du sie nicht brauchst.</p>
          <Button size="sm" className="mt-3" onClick={() => navigate("process")}>Zum Process Manager</Button>
        </Card>

        <Card title="Windows-Gaming-Einstellungen">
          {!win.data ? <Spinner /> : (
            <>
              <Row label="Spielmodus" value={win.data.gameMode == null ? null : win.data.gameMode ? "An" : "Aus"} action={<Link target="settings:gamemode" />} />
              <Row label="Hardwarebeschl. GPU-Planung" value={win.data.hagsMode == null ? "Windows-Standard" : win.data.hagsMode === 2 ? "An" : "Aus"} action={<Link target="settings:graphics" />} />
              <Row label="Optimierungen für Fensterspiele" value={win.data.windowedOptimizations == null ? "Windows-Standard" : win.data.windowedOptimizations ? "An" : "Aus"} action={<Link target="settings:graphics" />} />
              <Row label="Variable Aktualisierungsrate (VRR)" value={win.data.vrrOptimize == null ? "Windows-Standard" : win.data.vrrOptimize ? "An" : "Aus"} action={<Link target="settings:graphics" />} />
              <Row label="Xbox Game Bar" value="Einstellungen" action={<Link target="settings:gamebar" />} />
              <Button size="sm" className="mt-3" onClick={() => navigate("windows")}>Gaming-Tweaks anwenden</Button>
            </>
          )}
        </Card>
      </div>

      <div className="grid gap-4 lg:grid-cols-3">
        <Card title="Frame-Limit">
          <p className="text-sm leading-relaxed text-(--color-muted)">
            Ein FPS-Limit knapp unter der stabil erreichbaren Bildrate sorgt für gleichmäßige Frametimes und senkt bei GPU-Limit die Latenz, weil sich keine Bilder in der Warteschlange stauen.
            Bei G-SYNC/FreeSync: Limit 3–4 FPS unter der Monitorfrequenz, damit VRR aktiv bleibt.
            Das Limit im Spiel ist meist besser als im Treiber.
          </p>
        </Card>
        <Card title="V-Sync">
          <p className="text-sm leading-relaxed text-(--color-muted)">
            V-Sync verhindert Tearing, fügt aber Latenz hinzu – besonders, wenn die FPS über der Monitorfrequenz liegen.
            Kompetitiv: V-Sync aus. Mit VRR-Monitor: V-Sync im Treiber an + FPS-Limit knapp darunter ist eine bewährte Kombination für tearing-freies Bild mit geringer Latenz.
          </p>
        </Card>
        <Card title="Reflex & Anti-Lag">
          <p className="text-sm leading-relaxed text-(--color-muted)">
            NVIDIA Reflex und AMD Anti-Lag 2 müssen vom Spiel unterstützt werden und wirken am stärksten im GPU-Limit.
            Welche deiner Spiele das können, steht unter <button className="text-violet-300 underline" onClick={() => navigate("profiles")}>Game Profiles</button>.
          </p>
        </Card>
      </div>
      <InfoNote tone="warn">Keine Einstellung garantiert mehr FPS. Prüfe jede Änderung mit derselben Spielszene vorher und nachher.</InfoNote>
    </div>
  );
}

function MiniMeter({ label, v }: { label: string; v: number | null }) {
  return (
    <div>
      <div className="mb-1 flex justify-between text-xs"><span className="text-(--color-muted)">{label}</span><span className="tabular-nums">{pct(v)}</span></div>
      <Meter value={v} accent={v != null && v >= 90 ? "red" : "violet"} />
    </div>
  );
}

export function Link({ target }: { target: string }) {
  return (
    <button onClick={() => api.openExternal(target)} className="text-(--color-faint) hover:text-violet-300" title="Öffnen">
      <ExternalLink size={13} />
    </button>
  );
}
