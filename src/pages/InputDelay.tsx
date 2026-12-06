import { t } from "../lib/i18n";
import { Keyboard, Monitor, Mouse, MousePointerClick, Usb } from "lucide-react";
import { api } from "../lib/ipc";
import { useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, InfoNote, PageHeader, Pill, Row, Spinner } from "../components/ui/primitives";
import { Link } from "./Gaming";

export function InputDelay() {
  const { navigate } = useApp();
  const info = useLoad(() => api.getInputInfo());
  const tweaks = useLoad(() => api.listTweaks());
  const tw = (id: string) => tweaks.data?.find((x) => x.id === id);
  const status = (id: string) => {
    const s = tw(id)?.status;
    return s === "optimized" ? <Pill color="green">{t("Optimized")}</Pill> : s ? <Pill color="amber">{t("Not optimized")}</Pill> : null;
  };
  const i = info.data;
  const accelOff = i?.mouseSpeed === "0";
  const delayLabel = ["≈ 250 ms", "≈ 500 ms", "≈ 750 ms", "≈ 1 s"][Number(i?.keyboardDelay ?? -1)] ?? null;

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Input Delay & Low Latency" subtitle={t("What really helps – and what only helps in certain situations.")} icon={<MousePointerClick size={20} />} />
      {(!i || !tweaks.data) && <Spinner />}
      {i && (
        <div className="grid gap-4 lg:grid-cols-2">
          <Card title={t("Mouse")} icon={<Mouse size={14} />} action={status("mouse_accel_off")}>
            <Row label={t("Pointer acceleration")} value={i.mouseSpeed == null ? t("Windows default (on)") : accelOff ? t("Off") : t("On")} action={<Link target="settings:mouse" />} />
            <Row label={t("Pointer speed")} value={i.mouseSensitivity ? `${i.mouseSensitivity} / 20${i.mouseSensitivity === "10" ? ` (1:1, ${t("recommended")})` : ""}` : null} />
            <Row label={t("Polling rate")} value={null} reason={t("Windows doesn’t expose the mouse polling rate – it is only visible in the manufacturer software.")} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">
              {t("Acceleration off and speed 10/20 give a 1:1 mapping. Games with raw input ignore these settings anyway. A 1000 Hz polling rate lowers input delay by up to ~7 ms compared to 125 Hz; higher rates bring much less and cost CPU time.")}
            </p>
          </Card>
          <Card title={t("Keyboard")} icon={<Keyboard size={14} />} action={status("keyboard_delay_min")}>
            <Row label={t("Repeat delay")} value={delayLabel} />
            <Row label={t("Repeat rate")} value={i.keyboardSpeed ? `${i.keyboardSpeed} / 31` : null} />
            <Row label={t("Sticky Keys shortcut")} value={tw("sticky_keys_hotkey_off")?.status === "optimized" ? t("Off") : t("On")} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">{t("Repeat delay and rate only affect held keys (text, menus), not reaction time in games. The pop-up shortcuts, however, are a real nuisance while gaming.")}</p>
          </Card>
          <Card title={t("USB & power")} icon={<Usb size={14} />}>
            <Row label={t("USB power saving")} value={tw("usb_suspend_off")?.status === "optimized" ? t("Off") : t("On (default)")} action={status("usb_suspend_off")} />
            <Row label={t("PCIe power saving")} value={tw("pcie_aspm_off")?.status === "optimized" ? t("Off") : t("On (default)")} action={status("pcie_aspm_off")} />
            <Row label={t("Min. processor state")} value={tw("proc_min_100")?.assigns[0]?.current ? `${tw("proc_min_100")!.assigns[0]!.current} %` : null} action={status("proc_min_100")} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">{t("USB power saving mainly fixes dropouts/disconnects. CPU and PCIe power saving can cause wake-up delays – the effect depends on the system.")}</p>
            <Button size="sm" className="mt-3" onClick={() => navigate("quick")}>{t("Apply the “Low Latency” profile")}</Button>
          </Card>
          <Card title={t("GPU latency & display")} icon={<Monitor size={14} />}>
            <Row label={t("Variable refresh rate (VRR)")} value={i.vrrOptimize == null ? t("Windows default") : i.vrrOptimize ? t("On") : t("Off")} action={<Link target="settings:graphics" />} />
            <Row label="G-SYNC / FreeSync" value={null} reason={t("The monitor’s VRR status is only visible in the driver software (NVIDIA/AMD).")} />
            <Row label={t("Optimizations for windowed games")} value={i.windowedOptimizations == null ? t("Windows default") : i.windowedOptimizations ? t("On") : t("Off")} />
            <Row label={t("GPU scheduling (HAGS)")} value={i.hagsMode == null ? t("Windows default") : i.hagsMode === 2 ? t("On") : t("Off")} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">{t("The biggest latency levers: Reflex/Anti-Lag in the game, an FPS limit just below your stable rate, V-Sync off (or VRR + limit) and a high frame rate.")}</p>
            <Button size="sm" className="mt-3" onClick={() => navigate("hardware")}>{t("View vendor features")}</Button>
          </Card>
        </div>
      )}
      <Card title={t("System latency (DPC/ISR)")}>
        <p className="text-sm leading-relaxed text-(--color-muted)">
          {t("DPC/ISR latencies from drivers cause audio crackling and micro-stutter. Reliable measurement needs kernel tracing; WRATH deliberately doesn’t install a driver for that. Recommended diagnostic tool: LatencyMon (free). High values for ndis.sys/wdf01000.sys point to network or USB drivers, for nvlddmkm.sys/amdkmdag.sys to the graphics driver.")}
        </p>
        <Button size="sm" className="mt-3" onClick={() => api.openExternal("tool:latencymon")}>{t("LatencyMon (official site)")}</Button>
      </Card>
      <InfoNote tone="warn">{t("No setting guarantees a specific input-lag reduction. The effect depends on hardware, game and load.")}</InfoNote>
    </div>
  );
}
