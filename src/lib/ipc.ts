/**
 * Typisierte IPC-Schicht – spiegelt 1:1 `src-tauri/src/commands/mod.rs`.
 * Außerhalb von Tauri werfen alle Aufrufe `BackendUnavailableError`.
 * Es gibt bewusst KEINE Mock-Daten.
 */
import { invoke } from "@tauri-apps/api/core";

export class BackendUnavailableError extends Error {
  constructor() {
    super("Backend nicht verbunden – die App läuft außerhalb von Tauri.");
  }
}

export const isTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) throw new BackendUnavailableError();
  try {
    return await invoke<T>(cmd, args);
  } catch (e) {
    throw new Error(typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
  }
}

/* ── Typen ───────────────────────────────────────────────────────── */

export type GpuVendor = "nvidia" | "amd" | "intel" | "other";

export interface SystemInfo {
  os: { name: string | null; version: string | null; longVersion: string | null; kernel: string | null; hostname: string | null; uptimeSecs: number };
  cpu: { model: string | null; vendor: string | null; physicalCores: number | null; logicalCores: number; maxClockMhz: number | null };
  memory: { totalBytes: number; totalSwapBytes: number };
  gpus: Array<{
    name: string | null; vendor: GpuVendor; driverVersion: string | null; driverDate: string | null;
    vramBytes: number | null; vramCapped: boolean; currentResolution: string | null; refreshRateHz: number | null;
  }>;
  mainboard: { manufacturer: string | null; product: string | null } | null;
  disks: Array<{ name: string; mountPoint: string; fileSystem: string; kind: string; removable: boolean; totalBytes: number; availableBytes: number }>;
  notes: string[];
}

export interface GpuLive {
  source: string; usage: number | null; vramUsedBytes: number | null; vramTotalBytes: number | null; vramUsage: number | null;
  tempC: number | null; clockMhz: number | null; memClockMhz: number | null; powerW: number | null;
}

export interface LiveMetrics {
  timestampMs: number; cpuUsage: number | null; cpuPerCore: number[]; cpuReportedMhz: number | null;
  ramUsedBytes: number; ramTotalBytes: number; ramUsage: number | null; swapUsedBytes: number;
  netRxBytesPerSec: number | null; netTxBytesPerSec: number | null; gpu: GpuLive | null;
  unavailable: Array<{ metric: string; reason: string }>;
}

export interface Settings {
  monitoringIntervalMs: number; historySecs: number; latencyHost: string; latencyPort: number;
  autoGamingEnabled: boolean; autoGamingProfile: string; gameProfiles: Record<string, string>;
  customProfile: string[]; favorites: string[]; customGames: Array<{ id: string; name: string; exe: string }>;
  session: { sessionId: string; profileId: string; startedMs: number; auto: boolean; game: string | null } | null;
  reduceMotion: boolean;
  migratedFromNexus: boolean;
}

export type TweakStatus = "optimized" | "default" | "custom" | "unknown";
export type Benefit = "performance" | "stability" | "comfort" | "config";

export interface Tweak {
  id: string; name: string; category: "gaming" | "input" | "power" | "visual" | "background" | "privacy";
  benefit: Benefit; description: string; technical: string; effect: string; downsides: string;
  activation: "immediate" | "signout" | "restart"; needsAdmin: boolean; status: TweakStatus; error: string | null;
  assigns: Array<{ target: string; current: string; optimized: string; default: string }>; undoable: boolean;
}

export interface Profile { id: string; name: string; description: string; tweaks: string[]; powerScheme: string | null; changes: string[] }
export interface ProfileReport { sessionId: string; applied: string[]; unchanged: string[]; failed: Array<[string, string]>; notes: string[] }
export interface BatchReport { ok: string[]; unchanged: string[]; failed: Array<[string, string]> }
export interface PowerPlan { guid: string; name: string; active: boolean }
export interface StartupEntry { id: string; name: string; command: string; source: string; sourceLabel: string; enabled: boolean; needsAdmin: boolean }

export interface Recommendation {
  id: string; priority: "high" | "medium" | "low" | "info"; kind: Benefit | "not_recommended";
  title: string; description: string; reason: string; expected: string; downside: string;
  difficulty: string; reversible: boolean; action: string | null;
}
export interface Analysis { steps: Array<[string, string]>; recommendations: Recommendation[] }

export type ChangeState = "pending" | "applied" | "reverted" | "failed" | "interrupted";
export interface ChangeRecord {
  id: string; sessionId: string; source: string; title: string; targetLabel: string;
  beforeLabel: string; afterLabel: string; state: ChangeState; createdMs: number; updatedMs: number; error: string | null;
}

export interface ProcessInfo {
  pid: number; parentPid: number | null; name: string; exe: string | null; cpu: number; memoryBytes: number;
  class: "critical" | "caution" | "normal"; overlay: string | null; runTimeSecs: number;
}

export interface FileEntry { path: string; bytes: number }
export interface CleanCategory {
  id: string; name: string; description: string; downside: string; roots: string[];
  fileCount: number; totalBytes: number; preview: FileEntry[]; skipped: number;
}
export interface ScanResult { scanId: string; categories: CleanCategory[]; totalBytes: number }
export interface CleanResult { deletedFiles: number; freedBytes: number; failed: number }
export interface LargeFiles { root: string; files: FileEntry[]; scannedFiles: number; truncated: boolean }

export interface Adapter { name: string; guid: string; kind: string; ipv4: string[]; dhcp: boolean; dnsStatic: string[]; dnsDhcp: string[] }
export interface LatencyResult {
  host: string; address: string; port: number; samples: Array<number | null>; sent: number; received: number;
  lossPercent: number; minMs: number | null; avgMs: number | null; maxMs: number | null; jitterMs: number | null;
}
export interface DnsBench { server: string; label: string; queries: number; answered: number; avgMs: number | null; minMs: number | null; maxMs: number | null }

export interface ConfigFile { path: string; exists: boolean; isDir: boolean; bytes: number }
export interface Game {
  id: string; name: string; installed: boolean; custom: boolean; source: string | null; installDir: string | null; exe: string | null;
  processNames: string[]; configs: ConfigFile[]; reflex: "yes" | "no" | "unknown"; antiLag2: "yes" | "no" | "unknown";
  tips: string[]; lastPlayedMs: number | null; gpuPreference: number | null;
}
export interface BackupManifest { id: string; gameId: string; createdMs: number; note: string; entries: Array<[string, string]>; bytes: number }

export interface InputInfo {
  mouseSensitivity: string | null; mouseSpeed: string | null; mouseThresholds: [string, string] | null;
  keyboardDelay: string | null; keyboardSpeed: string | null; hagsMode: number | null; directxGlobal: string | null;
  vrrOptimize: boolean | null; windowedOptimizations: boolean | null; gameMode: boolean | null;
}

export interface BenchMetric { key: string; label: string; unit: string; higherIsBetter: boolean; min: number | null; max: number | null; avg: number | null; stddev: number | null; samples: number }
export interface BenchRun { id: string; label: string; kind: string; createdMs: number; durationSecs: number; powerPlan: string | null; metrics: BenchMetric[]; background: Array<[string, number]> }

export interface DisplayMode { width: number; height: number; hz: number }
export interface DisplayInfo {
  device: string; adapter: string; monitor: string | null; primary: boolean;
  current: DisplayMode | null; saved: DisplayMode | null; native: DisplayMode | null;
  modes: DisplayMode[]; fixedOutput: number | null;
}
export interface BuiltinPreset { id: string; name: string; width: number; height: number; category: string }
export interface CustomPreset { id: string; name: string; width: number; height: number; refresh: number | null; category: string; comment: string }
export interface DisplayPresets { builtin: BuiltinPreset[]; custom: CustomPreset[]; categories: string[]; favorites: string[] }
export interface PendingDisplay { token: string; device: string; width: number; height: number; hz: number; deadlineMs: number }
export type ScalingMode = "keep" | "stretch" | "center" | "default";

export interface UpdateInfo { available: boolean; current: string; version: string | null; notes: string | null }

/* ── Commands ────────────────────────────────────────────────────── */

export const api = {
  getSystemInfo: () => call<SystemInfo>("get_system_info"),
  getLiveMetrics: () => call<LiveMetrics>("get_live_metrics"),
  getAppVersion: () => call<string>("get_app_version"),
  getSettings: () => call<Settings>("get_settings"),
  updateSettings: (patch: Partial<Pick<Settings, "monitoringIntervalMs" | "latencyHost" | "latencyPort" | "autoGamingEnabled" | "autoGamingProfile" | "reduceMotion">>) =>
    call<Settings>("update_settings", { patch }),
  getSelfAutostart: () => call<boolean>("get_self_autostart"),
  setSelfAutostart: (enabled: boolean) => call<boolean>("set_self_autostart", { enabled }),
  openExternal: (target: string) => call<void>("open_external", { target }),
  revealPath: (path: string) => call<void>("reveal_path", { path }),

  listTweaks: () => call<Tweak[]>("list_tweaks"),
  applyTweak: (id: string) => call<Tweak>("apply_tweak", { id }),
  undoTweak: (id: string) => call<Tweak>("undo_tweak", { id }),
  resetTweak: (id: string) => call<Tweak>("reset_tweak", { id }),
  toggleFavorite: (id: string) => call<string[]>("toggle_favorite", { id }),
  listProfiles: () => call<Profile[]>("list_profiles"),
  setCustomProfile: (tweaks: string[]) => call<Profile[]>("set_custom_profile", { tweaks }),
  applyProfile: (id: string) => call<ProfileReport>("apply_profile", { id }),
  stopGamingMode: () => call<BatchReport>("stop_gaming_mode"),
  restoreDefaults: () => call<BatchReport>("restore_defaults"),
  analyzeSystem: () => call<Analysis>("analyze_system"),
  applyRecommendations: (actions: string[]) => call<ProfileReport>("apply_recommendations", { actions }),

  listPowerPlans: () => call<PowerPlan[]>("list_power_plans"),
  setPowerPlan: (guid: string) => call<PowerPlan[]>("set_power_plan", { guid }),
  addPowerPlan: (kind: "ultimate" | "high") => call<PowerPlan[]>("add_power_plan", { kind }),
  listStartup: () => call<StartupEntry[]>("list_startup"),
  setStartup: (id: string, enabled: boolean) => call<StartupEntry[]>("set_startup", { id, enabled }),

  listChanges: () => call<ChangeRecord[]>("list_changes"),
  undoChange: (id: string) => call<ChangeRecord[]>("undo_change", { id }),
  undoSession: (sessionId: string) => call<BatchReport>("undo_session", { sessionId }),
  clearHistory: () => call<number>("clear_history"),
  exportData: (what: "journal" | "profile") => call<string>("export_data", { what }),
  importProfile: () => call<Settings | null>("import_profile"),
  createRestorePoint: () => call<void>("create_restore_point"),

  listProcesses: () => call<ProcessInfo[]>("list_processes"),
  killProcess: (pid: number, name: string) => call<void>("kill_process", { pid, name }),

  cleanerScan: () => call<ScanResult>("cleaner_scan"),
  cleanerClean: (scanId: string, categories: string[]) => call<CleanResult>("cleaner_clean", { scanId, categories }),
  findLargeFiles: (minMb: number) => call<LargeFiles>("find_large_files", { minMb }),

  listAdapters: () => call<Adapter[]>("list_adapters"),
  measureLatency: (host: string, port: number, count: number) => call<LatencyResult>("measure_latency", { host, port, count }),
  dnsBenchmark: (custom?: string) => call<DnsBench[]>("dns_benchmark", { custom: custom || null }),
  setDns: (adapter: string, profile: string, primary?: string, secondary?: string) =>
    call<Adapter[]>("set_dns", { adapter, profile, primary: primary || null, secondary: secondary || null }),
  flushDns: () => call<void>("flush_dns"),

  listGames: (refresh = false) => call<Game[]>("list_games", { refresh }),
  pickExe: () => call<string | null>("pick_exe"),
  addCustomGame: (name: string, exe: string) => call<Game[]>("add_custom_game", { name, exe }),
  removeCustomGame: (id: string) => call<Game[]>("remove_custom_game", { id }),
  backupGameConfig: (id: string) => call<BackupManifest>("backup_game_config", { id }),
  listGameBackups: (id: string) => call<BackupManifest[]>("list_game_backups", { id }),
  restoreGameConfig: (id: string, backupId: string) => call<BackupManifest>("restore_game_config", { id, backupId }),
  setGpuPreference: (id: string, preference: 0 | 1 | 2) => call<Game[]>("set_gpu_preference", { id, preference }),
  setGameProfile: (id: string, profile: string | null) => call<Settings>("set_game_profile", { id, profile }),

  getInputInfo: () => call<InputInfo>("get_input_info"),

  runBenchmark: (kind: "system" | "cpu" | "memory", seconds: number, label: string) => call<BenchRun>("run_benchmark", { kind, seconds, label }),
  listBenchmarks: () => call<BenchRun[]>("list_benchmarks"),
  deleteBenchmark: (id: string) => call<BenchRun[]>("delete_benchmark", { id }),

  listDisplays: () => call<DisplayInfo[]>("list_displays"),
  listDisplayPresets: () => call<DisplayPresets>("list_display_presets"),
  saveDisplayPreset: (preset: { id?: string; name: string; width: number; height: number; refresh: number | null; category: string; comment: string }) =>
    call<DisplayPresets>("save_display_preset", { preset }),
  deleteDisplayPreset: (id: string) => call<DisplayPresets>("delete_display_preset", { id }),
  toggleDisplayFavorite: (id: string) => call<DisplayPresets>("toggle_display_favorite", { id }),
  displayApply: (device: string, width: number, height: number, hz: number | null, scaling: ScalingMode) =>
    call<PendingDisplay>("display_apply", { device, width, height, hz, scaling }),
  displayConfirm: (token: string, persist: boolean) => call<DisplayInfo[]>("display_confirm", { token, persist }),
  displayRevert: (token: string) => call<DisplayInfo[]>("display_revert", { token }),
  displayRestoreSaved: (device: string) => call<DisplayInfo[]>("display_restore_saved", { device }),
  exportDisplayPresets: () => call<string>("export_display_presets"),
  importDisplayPresets: () => call<DisplayPresets | null>("import_display_presets"),

  checkUpdate: () => call<UpdateInfo>("check_update"),
  installUpdate: () => call<void>("install_update"),
};
