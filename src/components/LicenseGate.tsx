import { useEffect, useState, type ReactNode } from "react";
import { KeyRound, Loader2 } from "lucide-react";
import { t } from "../lib/i18n";
import { api, isTauri, type LicenseStatus } from "../lib/ipc";

/** Shows the activation screen until a valid license key has been entered once. */
export function LicenseGate({ children }: { children: ReactNode }) {
  const [status, setStatus] = useState<LicenseStatus | null>(null);
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauri()) return;
    api.licenseStatus().then(setStatus).catch(() => setStatus({ active: false, keyId: null, configured: false }));
  }, []);

  if (!isTauri() || status?.active) return <>{children}</>;
  if (!status) {
    return <div className="grid h-full place-items-center"><Loader2 className="animate-spin text-violet-300" size={28} /></div>;
  }

  const activate = async () => {
    setBusy(true);
    setError(null);
    try {
      setStatus(await api.licenseActivate(key));
    } catch (e) {
      setError(t((e as Error).message));
    }
    setBusy(false);
  };

  return (
    <div className="grid h-full place-items-center overflow-y-auto p-6">
      <div className="glass w-full max-w-lg p-8">
        <div className="mb-6 flex items-center gap-3">
          <img src="/wrath-logo.svg" alt="" className="h-12 w-12" draggable={false} />
          <div>
            <h1 className="text-xl font-bold">{t("Activate WRATH TWEAKS")}</h1>
            <p className="text-sm text-(--color-muted)">{t("Enter your license key once – you won’t be asked again on this PC.")}</p>
          </div>
        </div>
        {!status.configured && <p className="mb-4 rounded-lg border border-amber-300/20 bg-amber-300/5 px-3 py-2 text-sm text-amber-100">{t("License check is not configured in this build")}</p>}
        <label htmlFor="license-key" className="mb-1.5 block text-sm font-medium text-(--color-muted)">{t("License key")}</label>
        <textarea id="license-key" value={key} onChange={(e) => setKey(e.target.value)} rows={4} spellCheck={false} placeholder="WRATH-XXXXX-XXXXX-…"
          className="w-full resize-none rounded-lg border border-(--color-line) bg-black/30 p-3 font-mono text-xs outline-none focus:border-violet-400/50" />
        {error && <p className="mt-2 text-sm text-red-300" role="alert">{error}</p>}
        <button onClick={activate} disabled={busy || key.trim().length < 20}
          className="mt-4 inline-flex min-h-11 w-full items-center justify-center gap-2 rounded-lg border border-violet-400/40 bg-linear-to-r from-violet-600/70 to-cyan-500/40 px-4 font-semibold text-white disabled:cursor-not-allowed disabled:opacity-40">
          {busy ? <Loader2 size={16} className="animate-spin" /> : <KeyRound size={16} />} {t("Activate")}
        </button>
        <p className="mt-4 text-xs text-(--color-faint)">{t("You received the key after your purchase. Paste it here exactly as you got it – spaces and line breaks don’t matter.")}</p>
      </div>
    </div>
  );
}
