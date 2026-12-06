import { t } from "../lib/i18n";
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
  if (!c) throw new Error("AppContext missing");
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
  gaming: t("Gaming"),
  input: t("Input"),
  power: t("Power"),
  visual: t("Visuals"),
  background: t("Background"),
  privacy: t("Privacy"),
  network: t("Network"),
};

export const BENEFIT: Record<string, { label: string; color: string }> = {
  performance: { label: t("Performance"), color: "violet" },
  stability: { label: t("Stability"), color: "cyan" },
  comfort: { label: t("Comfort"), color: "green" },
  config: { label: t("Configuration"), color: "gray" },
  not_recommended: { label: t("Not recommended"), color: "red" },
};

export const ACTIVATION: Record<string, string> = {
  immediate: t("Takes effect immediately"),
  signout: t("Takes effect after signing out"),
  restart: t("Takes effect after a restart"),
};
