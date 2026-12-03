import { useEffect, useRef, useState } from "react";
import { api, type LiveMetrics } from "../lib/ipc";

export interface HistoryPoint {
  t: number;
  cpu: number | null;
  ram: number | null;
  rx: number | null;
  tx: number | null;
  gpu: number | null;
  vram: number | null;
}

/**
 * Fragt Live-Metriken im eingestellten Intervall ab.
 * - Pausiert automatisch, wenn das Fenster nicht sichtbar ist.
 * - Kein paralleles Polling: die nächste Abfrage startet erst nach der vorherigen.
 */
export function useLiveMetrics(intervalMs: number, historySecs: number, enabled = true) {
  const [latest, setLatest] = useState<LiveMetrics | null>(null);
  const [history, setHistory] = useState<HistoryPoint[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [paused, setPaused] = useState(document.visibilityState !== "visible");
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => {
    const onVis = () => setPaused(document.visibilityState !== "visible");
    document.addEventListener("visibilitychange", onVis);
    return () => document.removeEventListener("visibilitychange", onVis);
  }, []);

  useEffect(() => {
    if (!enabled || paused) return;
    let cancelled = false;
    const capacity = Math.max(2, Math.ceil((historySecs * 1000) / intervalMs));

    const tick = async () => {
      try {
        const m = await api.getLiveMetrics();
        if (cancelled) return;
        setLatest(m);
        setError(null);
        setHistory((h) => {
          const next = [
            ...h,
            { t: m.timestampMs, cpu: m.cpuUsage, ram: m.ramUsage, rx: m.netRxBytesPerSec, tx: m.netTxBytesPerSec, gpu: m.gpu?.usage ?? null, vram: m.gpu?.vramUsage ?? null },
          ];
          return next.length > capacity ? next.slice(next.length - capacity) : next;
        });
      } catch (e) {
        if (!cancelled) setError((e as Error).message);
      }
      if (!cancelled) timer.current = window.setTimeout(tick, intervalMs);
    };
    void tick();
    return () => {
      cancelled = true;
      window.clearTimeout(timer.current);
    };
  }, [intervalMs, historySecs, enabled, paused]);

  return { latest, history, error, paused };
}
