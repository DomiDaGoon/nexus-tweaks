import { useEffect, useState } from "react";
import { Download, X } from "lucide-react";
import { api, isTauri, type UpdateInfo } from "../lib/ipc";
import { Button } from "./ui/primitives";
import { useFeedback } from "./ui/feedback";

/** Prüft kurz nach dem Start einmal auf Updates und zeigt bei Bedarf einen Hinweis. */
export function UpdateBanner() {
  const fb = useFeedback();
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [hidden, setHidden] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!isTauri()) return;
    const t = window.setTimeout(() => {
      api.checkUpdate().then(setInfo).catch(() => {
        /* offline oder noch kein Release – still ignorieren */
      });
    }, 4000);
    return () => window.clearTimeout(t);
  }, []);

  if (!info?.available || hidden) return null;

  const install = async () => {
    const ok = await fb.confirm({
      title: `Update auf v${info.version} installieren?`,
      body: (
        <>
          {info.notes && <p className="mb-3 whitespace-pre-line">{info.notes}</p>}
          NEXUS lädt das signierte Update von GitHub, prüft die Signatur, installiert es und startet neu.
          Deine Einstellungen und das Änderungsprotokoll bleiben erhalten.
        </>
      ),
      confirmLabel: "Jetzt aktualisieren",
    });
    if (!ok) return;
    setBusy(true);
    await fb.run(() => api.installUpdate());
    setBusy(false);
  };

  return (
    <div className="flex items-center gap-3 border-b border-violet-400/30 bg-violet-500/15 px-4 py-2 text-sm">
      <Download size={16} className="text-violet-200" />
      <span className="flex-1">
        <b>Update verfügbar:</b> v{info.version} <span className="text-(--color-muted)">(installiert: v{info.current})</span>
      </span>
      <Button size="sm" variant="primary" busy={busy} onClick={install}>Jetzt aktualisieren</Button>
      <button onClick={() => setHidden(true)} className="text-(--color-muted) hover:text-white" aria-label="Ausblenden"><X size={16} /></button>
    </div>
  );
}
