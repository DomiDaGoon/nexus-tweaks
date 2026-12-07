import { useCallback, useEffect, useRef, useState } from "react";
import { api, isTauri, type OverlayConfig } from "../ipc";
import { cleanLibrary, FORMAT_VERSION, newDesign, newId, presets, type Design, type Library } from "./model";
import { renderSvg } from "./render";

/** Library (designs) + overlay state for Crosshair Lab, persisted through the backend. */
export function useLab() {
  const [lib, setLibState] = useState<Library | null>(null);
  const [overlay, setOverlay] = useState<OverlayConfig | null>(null);
  const [error, setError] = useState<string | null>(null);
  const saveTimer = useRef<number | undefined>(undefined);
  const latest = useRef<Library | null>(null);
  const overlayRef = useRef<OverlayConfig | null>(null);
  overlayRef.current = overlay;

  useEffect(() => {
    if (!isTauri()) {
      const l = { v: FORMAT_VERSION, designs: presets(), recent: [] };
      latest.current = l;
      setLibState(l);
      return;
    }
    (async () => {
      try {
        const raw = await api.crosshairLibGet();
        let l: Library;
        if (raw) l = cleanLibrary(JSON.parse(raw));
        else l = { v: FORMAT_VERSION, designs: presets(), recent: [] };
        latest.current = l;
        setLibState(l);
        setOverlay(await api.overlayGet());
      } catch (e) {
        setError((e as Error).message);
      }
    })();
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    let un: (() => void) | undefined;
    import("@tauri-apps/api/event").then(({ listen }) =>
      listen<boolean>("wrath://overlay-state", (e) => setOverlay((o) => (o ? { ...o, visible: e.payload } : o))).then((u) => (un = u)),
    );
    return () => un?.();
  }, []);

  const flush = useCallback(() => {
    if (!latest.current || !isTauri()) return;
    void api.crosshairLibSave(JSON.stringify(latest.current)).catch((e) => setError((e as Error).message));
  }, []);

  // Save pending changes when leaving the page.
  useEffect(() => () => {
    if (saveTimer.current) {
      window.clearTimeout(saveTimer.current);
      flush();
    }
  }, [flush]);

  const setLib = useCallback((f: (l: Library) => Library) => {
    setLibState((cur) => {
      if (!cur) return cur;
      const next = f(cur);
      latest.current = next;
      window.clearTimeout(saveTimer.current);
      saveTimer.current = window.setTimeout(() => {
        saveTimer.current = undefined;
        flush();
      }, 500);
      return next;
    });
  }, [flush]);

  const updateOverlay = useCallback(async (patch: Partial<OverlayConfig>) => {
    const cur = overlayRef.current;
    if (!cur) return;
    const next = await api.overlaySet({ ...cur, ...patch });
    setOverlay(next);
    return next;
  }, []);

  /** Keeps the overlay in sync when its design is edited. */
  const syncTimer = useRef<number | undefined>(undefined);
  const upsert = useCallback((d: Design) => {
    const stamped = { ...d, updatedMs: Date.now() };
    setLib((l) => ({ ...l, designs: l.designs.some((x) => x.id === d.id) ? l.designs.map((x) => (x.id === d.id ? stamped : x)) : [stamped, ...l.designs] }));
    const ov = overlayRef.current;
    const inSlots = ov?.slots.some((b) => b.designId === d.id);
    if (ov && (ov.designId === d.id || inSlots)) {
      window.clearTimeout(syncTimer.current);
      syncTimer.current = window.setTimeout(() => {
        const cur = overlayRef.current;
        if (!cur) return;
        const svg = renderSvg(stamped, { uid: "ov" });
        const patch: Partial<OverlayConfig> = {};
        if (cur.designId === d.id) patch.svg = svg;
        if (inSlots) patch.slots = cur.slots.map((b) => (b.designId === d.id ? { ...b, svg } : b));
        void updateOverlay(patch).catch(() => {});
      }, 250);
    }
  }, [setLib, updateOverlay]);

  const touch = useCallback((id: string) => setLib((l) => ({ ...l, recent: [id, ...l.recent.filter((x) => x !== id)].slice(0, 12) })), [setLib]);

  const create = useCallback((name: string, from?: Design) => {
    const d = from ? { ...structuredClone(from), id: newId(), name, createdMs: Date.now(), updatedMs: Date.now(), favorite: false } : newDesign(name);
    setLib((l) => ({ ...l, designs: [d, ...l.designs] }));
    return d;
  }, [setLib]);

  const remove = useCallback((id: string) => setLib((l) => ({ ...l, designs: l.designs.filter((d) => d.id !== id), recent: l.recent.filter((r) => r !== id) })), [setLib]);

  const useAsOverlay = useCallback((d: Design) => updateOverlay({ designId: d.id, svg: renderSvg(d, { uid: "ov" }), visible: true }), [updateOverlay]);

  return { lib, error, overlay, setLib, upsert, touch, create, remove, updateOverlay, useAsOverlay };
}

export type Lab = ReturnType<typeof useLab>;
