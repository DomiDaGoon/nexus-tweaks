import { t } from "../lib/i18n";
import { useEffect, useState } from "react";
import { Download, X } from "lucide-react";
import { api, isTauri, type UpdateInfo } from "../lib/ipc";
import { Button } from "./ui/primitives";
import { useFeedback } from "./ui/feedback";

/** Checks for updates once shortly after start and shows a notice if needed. */
export function UpdateBanner() {
  const fb = useFeedback();
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [hidden, setHidden] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!isTauri()) return;
    const t = window.setTimeout(() => {
      api.checkUpdate().then(setInfo).catch(() => {
        /* offline or no release yet – ignore */
      });
    }, 4000);
    return () => window.clearTimeout(t);
  }, []);

  if (!info?.available || hidden) return null;

  const install = async () => {
    const ok = await fb.confirm({
      title: t("Install update to v{v}?", { v: info.version ?? "" }),
      body: (
        <>
          {info.notes && <p className="mb-3 whitespace-pre-line">{info.notes}</p>}
          {t("WRATH downloads the signed update from GitHub, checks the signature, installs it and restarts. Your settings and change log are kept.")}
        </>
      ),
      confirmLabel: t("Update now"),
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
        <b>{t("Update available:")}</b> v{info.version} <span className="text-(--color-muted)">({t("installed: v{v}", { v: info.current })})</span>
      </span>
      <Button size="sm" variant="primary" busy={busy} onClick={install}>{t("Update now")}</Button>
      <button onClick={() => setHidden(true)} className="text-(--color-muted) hover:text-white" aria-label={t("Hide")}><X size={16} /></button>
    </div>
  );
}
