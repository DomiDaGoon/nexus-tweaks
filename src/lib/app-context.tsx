import { createContext, useContext } from "react";
import type { ModuleId } from "./modules";
import type { Settings, SystemInfo } from "./ipc";

export interface AppCtx {
  settings: Settings | null;
  setSettings: (s: Settings) => void;
  reloadSettings: () => Promise<void>;
  navigate: (id: ModuleId) => void;
  system: SystemInfo | null;
  systemError: string | null;
}

export const AppContext = createContext<AppCtx | null>(null);

export function useApp(): AppCtx {
  const c = useContext(AppContext);
  if (!c) throw new Error("AppContext fehlt");
  return c;
}

export const PROFILE_NAMES: Record<string, string> = {
  gaming: "Gaming Mode",
  max_performance: "Maximum Performance",
  low_latency: "Low Latency",
  balanced: "Balanced",
  custom: "Custom Profile",
};

export const CATEGORY_LABEL: Record<string, string> = {
  gaming: "Gaming",
  input: "Eingabe",
  power: "Energie",
  visual: "Darstellung",
  background: "Hintergrund",
  privacy: "Datenschutz",
};

export const BENEFIT: Record<string, { label: string; color: string }> = {
  performance: { label: "Performance", color: "violet" },
  stability: { label: "Stabilität", color: "cyan" },
  comfort: { label: "Komfort", color: "green" },
  config: { label: "Konfiguration", color: "gray" },
  not_recommended: { label: "Nicht empfohlen", color: "red" },
};

export const ACTIVATION: Record<string, string> = {
  immediate: "Sofort wirksam",
  signout: "Nach Abmelden wirksam",
  restart: "Nach Neustart wirksam",
};
