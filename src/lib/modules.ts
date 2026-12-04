import {
  Activity, Cpu, Flame, Gamepad2, Gauge, Layers, LayoutDashboard, MousePointerClick,
  Network, RotateCcw, Settings, SlidersHorizontal, Sparkles, Trash2, type LucideIcon,
} from "lucide-react";

/** Ehrlicher Implementierungsstatus jedes Moduls (Spec §22). */
export type ModuleStatus = "ready" | "partial";

export type ModuleId =
  | "dashboard" | "quick" | "fortnite" | "windows" | "gaming" | "profiles" | "hardware" | "input"
  | "network" | "process" | "benchmark" | "cleaner" | "restore" | "settings";

export interface ModuleDef {
  id: ModuleId;
  label: string;
  icon: LucideIcon;
  status: ModuleStatus;
  summary: string;
  /** Was (noch) nicht geht – wird im Modul angezeigt. */
  limits?: string;
  keywords: string[];
}

export const MODULES: ModuleDef[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard, status: "ready", summary: "Echtzeit-Überblick und OPTIMIZE MY PC.", keywords: ["optimize", "übersicht", "live", "temperatur", "auslastung"] },
  { id: "quick", label: "Quick Optimize", icon: Sparkles, status: "ready", summary: "Profile & Gaming Mode mit vollständiger Änderungsliste.", keywords: ["profil", "gaming mode", "low latency", "balanced", "maximum"] },
  { id: "windows", label: "Windows Tweaks", icon: SlidersHorizontal, status: "ready", summary: "Geprüfte Tweaks, Energieschemata und Autostart.", keywords: ["tweak", "energie", "autostart", "animation", "transparenz", "game bar", "dvr", "benachrichtigung"] },
  { id: "gaming", label: "Gaming Optimization", icon: Gamepad2, status: "ready", summary: "Limit-Analyse, Overlays, Frame-Limit & V-Sync.", limits: "FPS werden nicht gemessen – die Analyse nutzt CPU-, GPU-, RAM- und VRAM-Last.", keywords: ["limit", "bottleneck", "overlay", "vsync", "fps"] },
  { id: "fortnite", label: "Fortnite Potato", icon: Flame, status: "ready", summary: "Grafikprofile für Fortnite – von Standard Performance bis Ultra Low, mit Vorschau und Backup.", limits: "Ändert nur GameUserSettings.ini (von Epic vorgesehen). Render-Modus und HD-Texturen werden im Spiel bzw. Launcher eingestellt (Anleitung im Modul).", keywords: ["fortnite", "potato", "grafik", "fps", "performance mode", "gameusersettings"] },
  { id: "profiles", label: "Game Profiles", icon: Layers, status: "ready", summary: "Spielerkennung, Config-Backups, GPU-Präferenz, Auto-Profil.", keywords: ["spiel", "fortnite", "valorant", "cs2", "backup", "config"] },
  { id: "hardware", label: "CPU & GPU", icon: Cpu, status: "partial", summary: "Hardware, Treiber, Live-Werte, Herstellerlinks.", limits: "GPU-Livewerte (Last, Takt, Temperatur, VRAM) nur für NVIDIA. CPU-Temperatur nicht verfügbar.", keywords: ["nvidia", "amd", "intel", "treiber", "vram", "reflex"] },
  { id: "input", label: "Input Delay", icon: MousePointerClick, status: "ready", summary: "Maus, Tastatur, USB-Energie, Reflex/Anti-Lag, VRR.", limits: "Polling-Rate und DPC-Latenz sind ohne Treiber nicht zuverlässig messbar.", keywords: ["maus", "tastatur", "latenz", "usb", "reflex", "anti-lag", "gsync", "freesync"] },
  { id: "network", label: "Network", icon: Network, status: "ready", summary: "Latenz, Jitter, Verlust, DNS-Benchmark und -Profile.", keywords: ["ping", "dns", "jitter", "cloudflare", "quad9", "adapter"] },
  { id: "process", label: "Process Manager", icon: Activity, status: "ready", summary: "Prozesse mit Schutz systemkritischer Dienste.", keywords: ["prozess", "task", "beenden", "ram", "cpu"] },
  { id: "benchmark", label: "Benchmark", icon: Gauge, status: "partial", summary: "System-, CPU- und Speichertests mit Vorher/Nachher.", limits: "Keine FPS-/Frametime-Messung – dafür PresentMon nutzen.", keywords: ["benchmark", "test", "vergleich", "vorher", "nachher"] },
  { id: "cleaner", label: "Cleaner", icon: Trash2, status: "ready", summary: "Temp-Dateien, Shader-Caches, große Dateien.", keywords: ["cleaner", "temp", "speicher", "shader", "cache", "große dateien"] },
  { id: "restore", label: "Restore Center", icon: RotateCcw, status: "ready", summary: "Änderungsprotokoll, Undo, Export, Wiederherstellungspunkt.", keywords: ["undo", "rückgängig", "backup", "wiederherstellen", "export", "import"] },
  { id: "settings", label: "Settings", icon: Settings, status: "ready", summary: "App-Einstellungen, Autostart, Auto-Gaming.", keywords: ["einstellungen", "intervall", "autostart"] },
];

export const moduleById = (id: ModuleId): ModuleDef => MODULES.find((m) => m.id === id)!;
