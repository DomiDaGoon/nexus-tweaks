import { t } from "./i18n";
import type { ModuleId } from "./modules";

/** Release notes shown in the “What’s new” window – newest first. Texts are English source strings for t(). */
export interface ReleaseNote {
  version: string;
  items: Array<{ text: string; open?: ModuleId }>;
}

export const RELEASES: ReleaseNote[] = [
  {
    version: "1.7.0",
    items: [{ text: "WRATH TWEAKS is now activated with a license key – entered once, never asked again.", open: "settings" }],
  },
  {
    version: "1.6.8",
    items: [{ text: "Crosshair overlay: new “Only show in” setting – e.g. only in Fortnite. Tab out and the crosshair disappears.", open: "crosshair" }],
  },
  {
    version: "1.6.7",
    items: [{ text: "Spam macros: every key now has its own speed in ms – e.g. hold P: F every 1 ms, G every 3 ms.", open: "macros" }],
  },
  {
    version: "1.6.6",
    items: [{ text: "Macros: new “Spam while held” mode – hold a key and it (or other keys) is pressed again and again, 1–50 times per second.", open: "macros" }],
  },
  {
    version: "1.6.5",
    items: [{ text: "Settings: “Start with Windows” now opens WRATH TWEAKS normally – starting minimised is a separate option.", open: "settings" }],
  },
  {
    version: "1.6.4",
    items: [{ text: "New: a different crosshair per weapon key – e.g. E for the shotgun, 1 for the AR (Crosshair Lab → Overlay).", open: "crosshair" }],
  },
  {
    version: "1.6.3",
    items: [
      { text: "New: Crosshair Lab – design your own crosshair with lines, shapes, text and images, layers, outline and glow.", open: "crosshair" },
      { text: "Show your crosshair as a click-through overlay on top of any game, with a hotkey (default Ctrl+Shift+X)." },
      { text: "Save, duplicate, favorite and export your crosshairs as PNG, SVG or JSON." },
    ],
  },
  {
    version: "1.6.2",
    items: [{ text: "New: this “What’s new” window – after every update you see what changed." }],
  },
  {
    version: "1.6.1",
    items: [
      { text: "New Macros tab: pick a key (e.g. F) and keys that are pressed with it (e.g. G).", open: "macros" },
      { text: "Modes “Hold together” and “Tap once”, optional delay, block the original key, only active in one game." },
    ],
  },
  {
    version: "1.6.0",
    items: [
      { text: "Fortnite server ping: test your latency to Epic’s servers in every region.", open: "network" },
      { text: "New researched tweaks, e.g. optimizations for windowed games and limiting background update downloads.", open: "windows" },
    ],
  },
];

/** Compares "1.6.2"-style versions. */
export function cmpVersion(a: string, b: string): number {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d) return d;
  }
  return 0;
}

/** Notes newer than `seen` up to `current` (only the current one if nothing was seen yet). */
export function notesSince(seen: string | null, current: string): ReleaseNote[] {
  return RELEASES.filter((r) => cmpVersion(r.version, current) <= 0 && (seen ? cmpVersion(r.version, seen) > 0 : r.version === current));
}

export const whatsNewTitle = (v: string) => t("What’s new in v{v}", { v });
