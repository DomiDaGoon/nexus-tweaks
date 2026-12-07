import { t } from "../lib/i18n";
import {
  Activity, Cpu, Crosshair, Gamepad2, Gauge, Keyboard, Layers, LayoutDashboard, MousePointerClick,
  Network, RotateCcw, Settings, SlidersHorizontal, Sparkles, Trash2, type LucideIcon,
} from "lucide-react";

/** Honest implementation status of each module. */
export type ModuleStatus = "ready" | "partial";

export type ModuleId =
  | "dashboard" | "quick" | "windows" | "gaming" | "profiles" | "hardware" | "input" | "macros" | "crosshair"
  | "network" | "process" | "benchmark" | "cleaner" | "restore" | "settings";

export interface ModuleDef {
  id: ModuleId;
  label: string;
  icon: LucideIcon;
  status: ModuleStatus;
  summary: string;
  /** What doesn't work (yet) – shown in the module. */
  limits?: string;
  keywords: string[];
}

export const MODULES: ModuleDef[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard, status: "ready", summary: t("Real-time overview and OPTIMIZE MY PC."), keywords: ["optimize", "übersicht", "live", "temperatur", "auslastung"] },
  { id: "quick", label: "Quick Optimize", icon: Sparkles, status: "ready", summary: t("Profiles & Gaming Mode with a complete list of changes."), keywords: ["profil", "gaming mode", "low latency", "balanced", "maximum"] },
  { id: "windows", label: "Windows Tweaks", icon: SlidersHorizontal, status: "ready", summary: t("Verified tweaks, power plans and startup apps."), keywords: ["tweak", "energie", "autostart", "animation", "transparenz", "game bar", "dvr", "benachrichtigung"] },
  { id: "gaming", label: "Gaming Optimization", icon: Gamepad2, status: "ready", summary: t("Bottleneck analysis, overlays, frame limit & V-Sync."), limits: t("FPS are not measured – the analysis uses CPU, GPU, RAM and VRAM load."), keywords: ["limit", "bottleneck", "overlay", "vsync", "fps"] },
  { id: "profiles", label: "Game Profiles", icon: Layers, status: "ready", summary: t("Game detection, config backups, GPU preference, auto profile."), keywords: ["spiel", "fortnite", "valorant", "cs2", "backup", "config"] },
  { id: "hardware", label: "CPU & GPU", icon: Cpu, status: "partial", summary: t("Hardware, drivers, live values, vendor links."), limits: t("Live GPU values (load, clock, temperature, VRAM) only for NVIDIA. CPU temperature not available."), keywords: ["nvidia", "amd", "intel", "treiber", "vram", "reflex"] },
  { id: "input", label: "Input Delay", icon: MousePointerClick, status: "ready", summary: t("Mouse, keyboard, USB power, Reflex/Anti-Lag, VRR."), limits: t("Polling rate and DPC latency can’t be measured reliably without a driver."), keywords: ["maus", "tastatur", "latenz", "usb", "reflex", "anti-lag", "gsync", "freesync"] },
  { id: "macros", label: "Macros", icon: Keyboard, status: "ready", summary: t("Press extra keys automatically when you press a key."), limits: t("Keyboard only. Doesn’t work in programs running as administrator unless WRATH also runs as administrator."), keywords: ["macro", "makro", "taste", "key", "bind", "remap", "hotkey"] },
  { id: "crosshair", label: "Crosshair Lab", icon: Crosshair, status: "ready", summary: t("Design your own crosshair and show it as an overlay on top of any game."), limits: t("Not visible in exclusive fullscreen – use borderless or windowed fullscreen."), keywords: ["crosshair", "fadenkreuz", "overlay", "aim", "reticle", "designer"] },
  { id: "network", label: "Network", icon: Network, status: "ready", summary: t("Latency, jitter, loss, DNS benchmark and profiles."), keywords: ["ping", "dns", "jitter", "cloudflare", "quad9", "adapter"] },
  { id: "process", label: "Process Manager", icon: Activity, status: "ready", summary: t("Processes, with protection for system-critical services."), keywords: ["prozess", "task", "beenden", "ram", "cpu"] },
  { id: "benchmark", label: "Benchmark", icon: Gauge, status: "partial", summary: t("System, CPU and memory tests with before/after."), limits: t("No FPS/frame-time measurement – use PresentMon for that."), keywords: ["benchmark", "test", "vergleich", "vorher", "nachher"] },
  { id: "cleaner", label: "Cleaner", icon: Trash2, status: "ready", summary: t("Temp files, shader caches, large files."), keywords: ["cleaner", "temp", "speicher", "shader", "cache", "große dateien"] },
  { id: "restore", label: "Restore Center", icon: RotateCcw, status: "ready", summary: t("Change log, undo, export, restore point."), keywords: ["undo", "rückgängig", "backup", "wiederherstellen", "export", "import"] },
  { id: "settings", label: "Settings", icon: Settings, status: "ready", summary: t("App settings, autostart, auto gaming, language."), keywords: ["einstellungen", "intervall", "autostart", "language", "sprache"] },
];

export const moduleById = (id: ModuleId): ModuleDef => MODULES.find((m) => m.id === id)!;
