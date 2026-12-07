import { t } from "../lib/i18n";
import { useEffect, useState } from "react";
import { ArrowRight, Sparkles } from "lucide-react";
import { api, isTauri } from "../lib/ipc";
import { RELEASES, notesSince, whatsNewTitle, type ReleaseNote } from "../lib/whatsnew";
import type { ModuleId } from "../lib/modules";
import { Modal } from "./ui/feedback";
import { Button } from "./ui/primitives";

const KEY = "wrath.seenVersion";
/** Fire this event to open the window manually (e.g. from Settings). */
export const OPEN_WHATS_NEW = "wrath:whats-new";

function readSeen(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}
function writeSeen(v: string) {
  try {
    localStorage.setItem(KEY, v);
  } catch {
    /* storage unavailable */
  }
}

export function WhatsNew({ onNavigate }: { onNavigate: (m: ModuleId) => void }) {
  const [version, setVersion] = useState<string | null>(null);
  const [notes, setNotes] = useState<ReleaseNote[]>([]);

  useEffect(() => {
    if (!isTauri()) return;
    api.getAppVersion().then((v) => {
      const seen = readSeen();
      if (seen === v) return;
      const list = notesSince(seen, v);
      writeSeen(v);
      if (list.length) {
        setVersion(v);
        setNotes(list);
      }
    }).catch(() => {});
  }, []);

  useEffect(() => {
    const open = () => {
      api.getAppVersion().then((v) => {
        setVersion(v);
        setNotes(RELEASES.filter((r) => r.version === v).length ? RELEASES.filter((r) => r.version === v) : RELEASES.slice(0, 1));
      }).catch(() => {
        setVersion(RELEASES[0]!.version);
        setNotes(RELEASES.slice(0, 1));
      });
    };
    window.addEventListener(OPEN_WHATS_NEW, open);
    return () => window.removeEventListener(OPEN_WHATS_NEW, open);
  }, []);

  const close = () => setNotes([]);

  return (
    <Modal open={notes.length > 0} onClose={close} title={version ? whatsNewTitle(version) : ""}>
      <div className="space-y-5">
        {notes.map((r) => (
          <section key={r.version}>
            {notes.length > 1 && <h4 className="mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">v{r.version}</h4>}
            <ul className="space-y-2">
              {r.items.map((it, i) => (
                <li key={i} className="flex items-start gap-3 rounded-xl border border-(--color-line) bg-white/[0.03] p-3">
                  <Sparkles size={15} className="mt-0.5 shrink-0 text-violet-300" />
                  <span className="flex-1 text-sm leading-relaxed">{t(it.text)}</span>
                  {it.open && (
                    <button
                      onClick={() => {
                        onNavigate(it.open!);
                        close();
                      }}
                      className="inline-flex shrink-0 items-center gap-1 text-xs font-semibold text-violet-300 hover:text-white"
                    >
                      {t("Open")} <ArrowRight size={12} />
                    </button>
                  )}
                </li>
              ))}
            </ul>
          </section>
        ))}
        <div className="flex justify-end">
          <Button variant="primary" onClick={close}>{t("Got it")}</Button>
        </div>
      </div>
    </Modal>
  );
}
