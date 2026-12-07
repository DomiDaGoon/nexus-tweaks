import { t } from "./lib/i18n";
import { useCallback, useEffect, useMemo, useState } from "react";
import { AnimatePresence, MotionConfig, motion } from "framer-motion";
import { listen } from "@tauri-apps/api/event";
import { Sidebar } from "./components/layout/Sidebar";
import { Topbar, type AppNotice } from "./components/layout/Topbar";
import { FeedbackProvider, useFeedback } from "./components/ui/feedback";
import { UpdateBanner } from "./components/UpdateBanner";
import { LicenseGate } from "./components/LicenseGate";
import { WhatsNew } from "./components/WhatsNew";
import { useLiveMetrics } from "./hooks/useLiveMetrics";
import { useLoad } from "./hooks/useLoad";
import { AppContext, PROFILE_NAMES } from "./lib/app-context";
import { api, isTauri, type Settings } from "./lib/ipc";
import type { ModuleId } from "./lib/modules";
import { Benchmark } from "./pages/Benchmark";
import { Cleaner } from "./pages/Cleaner";
import { Dashboard } from "./pages/Dashboard";
import { GameProfiles } from "./pages/GameProfiles";
import { Gaming } from "./pages/Gaming";
import { Hardware } from "./pages/Hardware";
import { InputDelay } from "./pages/InputDelay";
import { Macros } from "./pages/Macros";
import { CrosshairLab } from "./pages/CrosshairLab";
import { NetworkPage } from "./pages/NetworkPage";
import { ProcessManager } from "./pages/ProcessManager";
import { QuickOptimize } from "./pages/QuickOptimize";
import { RestoreCenter } from "./pages/RestoreCenter";
import { SettingsPage } from "./pages/SettingsPage";
import { WindowsTweaks } from "./pages/WindowsTweaks";

/** Pages that show live values – polling only happens there. */
const LIVE_PAGES: ModuleId[] = ["dashboard", "gaming", "hardware"];

export default function App() {
  return (
    <FeedbackProvider>
      <LicenseGate>
        <Shell />
      </LicenseGate>
    </FeedbackProvider>
  );
}

function Shell() {
  const fb = useFeedback();
  const [active, setActive] = useState<ModuleId>("dashboard");
  const [collapsed, setCollapsed] = useState(() => window.innerWidth < 1200);
  const [version, setVersion] = useState<string | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const system = useLoad(() => api.getSystemInfo());

  const reloadSettings = useCallback(async () => {
    try {
      setSettings(await api.getSettings());
    } catch {
      /* outside Tauri */
    }
  }, []);

  useEffect(() => {
    void reloadSettings();
    api.getAppVersion().then(setVersion).catch(() => setVersion(null));
    const onResize = () => window.innerWidth < 900 && setCollapsed(true);
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [reloadSettings]);

  // Events from automatic profile activation
  useEffect(() => {
    if (!isTauri()) return;
    let un: (() => void) | undefined;
    listen<{ active: boolean; message: string }>("wrath://session", (e) => {
      fb.toast(e.payload.active ? "info" : "success", e.payload.message);
      void reloadSettings();
    }).then((u) => (un = u));
    let un2: (() => void) | undefined;
    listen<string>("wrath://notice", (e) => fb.toast("info", e.payload)).then((u) => (un2 = u));
    return () => {
      un?.();
      un2?.();
    };
  }, [fb, reloadSettings]);

  const live = useLiveMetrics(settings?.monitoringIntervalMs ?? 1000, settings?.historySecs ?? 180, LIVE_PAGES.includes(active));

  const backendOk = !isTauri() ? false : system.loading && !system.data ? null : !system.error;
  const notices = useMemo<AppNotice[]>(() => {
    const list: AppNotice[] = [];
    if (!isTauri()) list.push({ id: "no-tauri", level: "error", text: t("The interface is running in a browser – system functions are only available in the desktop app.") });
    system.data?.notes.forEach((n, i) => list.push({ id: `note-${i}`, level: "warn", text: n }));
    if (system.error && isTauri()) list.push({ id: "sys-err", level: "error", text: system.error });
    if (settings?.session) list.push({ id: "session", level: "info", text: t("{p} is active.", { p: PROFILE_NAMES[settings.session.profileId] ?? t("Profile") }) });
    return list;
  }, [system.data, system.error, settings?.session]);

  const ctx = useMemo(
    () => ({ settings, setSettings, reloadSettings, navigate: setActive, system: system.data, systemError: system.error }),
    [settings, reloadSettings, system.data, system.error],
  );

  const page = (() => {
    switch (active) {
      case "dashboard": return <Dashboard latest={live.latest} history={live.history} liveError={live.error} />;
      case "quick": return <QuickOptimize />;
      case "windows": return <WindowsTweaks />;
      case "gaming": return <Gaming latest={live.latest} history={live.history} />;
      case "profiles": return <GameProfiles />;
      case "hardware": return <Hardware latest={live.latest} />;
      case "input": return <InputDelay />;
      case "macros": return <Macros />;
      case "crosshair": return <CrosshairLab />;
      case "network": return <NetworkPage />;
      case "process": return <ProcessManager />;
      case "benchmark": return <Benchmark />;
      case "cleaner": return <Cleaner />;
      case "restore": return <RestoreCenter />;
      case "settings": return <SettingsPage version={version} />;
    }
  })();

  return (
    <AppContext.Provider value={ctx}>
      <MotionConfig reducedMotion={settings?.reduceMotion ? "always" : "user"}>
        <div className="flex h-full flex-col">
          <Topbar
            onNavigate={setActive}
            onToggleSidebar={() => setCollapsed((c) => !c)}
            notices={notices}
            backendOk={backendOk}
            monitoringPaused={live.paused || !LIVE_PAGES.includes(active)}
            sessionLabel={settings?.session ? t("{p} active", { p: PROFILE_NAMES[settings.session.profileId] ?? t("Profile") }) : null}
          />
          <UpdateBanner />
          <WhatsNew onNavigate={setActive} />
          <div className="flex min-h-0 flex-1">
            <Sidebar active={active} onSelect={setActive} collapsed={collapsed} />
            <main className="min-w-0 flex-1 overflow-y-auto p-4 md:p-6">
              <AnimatePresence mode="wait">
                <motion.div key={active} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -6 }} transition={{ duration: 0.16 }}>
                  {page}
                </motion.div>
              </AnimatePresence>
            </main>
          </div>
        </div>
      </MotionConfig>
    </AppContext.Provider>
  );
}
