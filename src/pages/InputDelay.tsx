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
  const t = (id: string) => tweaks.data?.find((x) => x.id === id);
  const status = (id: string) => {
    const s = t(id)?.status;
    return s === "optimized" ? <Pill color="green">Optimiert</Pill> : s ? <Pill color="amber">Nicht optimiert</Pill> : null;
  };
  const i = info.data;
  const accelOff = i?.mouseSpeed === "0";
  const delayLabel = ["≈ 250 ms", "≈ 500 ms", "≈ 750 ms", "≈ 1 s"][Number(i?.keyboardDelay ?? -1)] ?? null;

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader title="Input Delay & Low Latency" subtitle="Was wirklich hilft – und was nur in bestimmten Situationen etwas bringt." icon={<MousePointerClick size={20} />} />
      {(!i || !tweaks.data) && <Spinner />}
      {i && (
        <div className="grid gap-4 lg:grid-cols-2">
          <Card title="Maus" icon={<Mouse size={14} />} action={status("mouse_accel_off")}>
            <Row label="Zeigerbeschleunigung" value={i.mouseSpeed == null ? "Windows-Standard (an)" : accelOff ? "Aus" : "An"} action={<Link target="settings:mouse" />} />
            <Row label="Zeigergeschwindigkeit" value={i.mouseSensitivity ? `${i.mouseSensitivity} / 20${i.mouseSensitivity === "10" ? " (1:1, empfohlen)" : ""}` : null} />
            <Row label="Polling-Rate" value={null} reason="Windows stellt die Abfragerate der Maus nicht bereit – sie ist nur in der Hersteller-Software sichtbar." />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">
              Beschleunigung aus und Geschwindigkeit 10/20 ergeben eine 1:1-Übertragung. Spiele mit Raw Input ignorieren diese Einstellungen ohnehin.
              1000 Hz Polling-Rate senkt die Eingabeverzögerung gegenüber 125 Hz um bis zu ~7 ms; höhere Raten bringen deutlich weniger und kosten CPU-Zeit.
            </p>
          </Card>
          <Card title="Tastatur" icon={<Keyboard size={14} />} action={status("keyboard_delay_min")}>
            <Row label="Wiederholverzögerung" value={delayLabel} />
            <Row label="Wiederholrate" value={i.keyboardSpeed ? `${i.keyboardSpeed} / 31` : null} />
            <Row label="Einrastfunktion-Shortcut" value={t("sticky_keys_hotkey_off")?.status === "optimized" ? "Aus" : "An"} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">Wiederholverzögerung und -rate betreffen nur gehaltene Tasten (Text, Menüs), nicht die Reaktionszeit im Spiel. Die Popup-Shortcuts sind dagegen eine echte Störquelle beim Spielen.</p>
          </Card>
          <Card title="USB & Energie" icon={<Usb size={14} />}>
            <Row label="USB-Energiesparen" value={t("usb_suspend_off")?.status === "optimized" ? "Aus" : "An (Standard)"} action={status("usb_suspend_off")} />
            <Row label="PCIe-Energiesparen" value={t("pcie_aspm_off")?.status === "optimized" ? "Aus" : "An (Standard)"} action={status("pcie_aspm_off")} />
            <Row label="Min. Prozessorzustand" value={t("proc_min_100")?.assigns[0]?.current ? `${t("proc_min_100")!.assigns[0]!.current} %` : null} action={status("proc_min_100")} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">USB-Energiesparen behebt vor allem Aussetzer/Verbindungsabbrüche. CPU- und PCIe-Energiesparen können Aufwach-Verzögerungen verursachen – Wirkung ist systemabhängig.</p>
            <Button size="sm" className="mt-3" onClick={() => navigate("quick")}>Profil „Low Latency“ anwenden</Button>
          </Card>
          <Card title="GPU-Latenz & Anzeige" icon={<Monitor size={14} />}>
            <Row label="Variable Aktualisierungsrate (VRR)" value={i.vrrOptimize == null ? "Windows-Standard" : i.vrrOptimize ? "An" : "Aus"} action={<Link target="settings:graphics" />} />
            <Row label="G-SYNC / FreeSync" value={null} reason="Der VRR-Status des Monitors ist nur in der Treiber-Software (NVIDIA/AMD) einsehbar." />
            <Row label="Optimierungen für Fensterspiele" value={i.windowedOptimizations == null ? "Windows-Standard" : i.windowedOptimizations ? "An" : "Aus"} />
            <Row label="GPU-Planung (HAGS)" value={i.hagsMode == null ? "Windows-Standard" : i.hagsMode === 2 ? "An" : "Aus"} />
            <p className="mt-3 text-xs leading-relaxed text-(--color-muted)">Die größten Latenzhebel: Reflex/Anti-Lag im Spiel, FPS-Limit knapp unter der stabil erreichbaren Rate, V-Sync aus (oder VRR + Limit) und eine hohe Bildrate.</p>
            <Button size="sm" className="mt-3" onClick={() => navigate("hardware")}>Herstellerfunktionen ansehen</Button>
          </Card>
        </div>
      )}
      <Card title="Systemlatenz (DPC/ISR)">
        <p className="text-sm leading-relaxed text-(--color-muted)">
          DPC-/ISR-Latenzen von Treibern verursachen Audioknackser und Mikroruckler. Eine zuverlässige Messung braucht Kernel-Tracing; NEXUS installiert dafür bewusst keinen Treiber.
          Empfohlenes Diagnosewerkzeug: LatencyMon (kostenlos). Hohe Werte bei <i>ndis.sys</i>/<i>wdf01000.sys</i> deuten auf Netzwerk- bzw. USB-Treiber hin, bei <i>nvlddmkm.sys</i>/<i>amdkmdag.sys</i> auf den Grafiktreiber.
        </p>
        <Button size="sm" className="mt-3" onClick={() => api.openExternal("tool:latencymon")}>LatencyMon (offizielle Seite)</Button>
      </Card>
      <InfoNote tone="warn">Keine Einstellung garantiert eine bestimmte Input-Lag-Reduzierung. Wirksamkeit hängt von Hardware, Spiel und Auslastung ab.</InfoNote>
    </div>
  );
}
