import { t } from "../../lib/i18n";
import { createContext, useCallback, useContext, useRef, useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { AlertTriangle, CheckCircle2, Info, X, XCircle } from "lucide-react";
import { Button } from "./primitives";

type ToastKind = "success" | "error" | "info" | "warn";
interface Toast { id: number; kind: ToastKind; text: string }

interface ConfirmOptions {
  title: string;
  body: ReactNode;
  confirmLabel?: string;
  danger?: boolean;
}

interface Feedback {
  toast: (kind: ToastKind, text: string) => void;
  confirm: (o: ConfirmOptions) => Promise<boolean>;
  /** Runs an action and shows success/error as a toast. */
  run: <T>(fn: () => Promise<T>, success?: string | ((r: T) => string)) => Promise<T | undefined>;
}

const Ctx = createContext<Feedback | null>(null);

export function useFeedback(): Feedback {
  const c = useContext(Ctx);
  if (!c) throw new Error("FeedbackProvider missing");
  return c;
}

const ICON = { success: CheckCircle2, error: XCircle, info: Info, warn: AlertTriangle };
const COLOR = { success: "text-emerald-300", error: "text-red-300", info: "text-cyan-300", warn: "text-amber-300" };

export function FeedbackProvider({ children }: { children: ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [dialog, setDialog] = useState<(ConfirmOptions & { resolve: (v: boolean) => void }) | null>(null);
  const nextId = useRef(1);

  const toast = useCallback((kind: ToastKind, text: string) => {
    const id = nextId.current++;
    setToasts((list) => [...list.slice(-4), { id, kind, text }]);
    window.setTimeout(() => setToasts((list) => list.filter((x) => x.id !== id)), kind === "error" ? 9000 : 5000);
  }, []);

  const confirm = useCallback((o: ConfirmOptions) => new Promise<boolean>((resolve) => setDialog({ ...o, resolve })), []);

  const run = useCallback(
    async <T,>(fn: () => Promise<T>, success?: string | ((r: T) => string)) => {
      try {
        const r = await fn();
        if (success) toast("success", typeof success === "function" ? success(r) : success);
        return r;
      } catch (e) {
        toast("error", (e as Error).message);
        return undefined;
      }
    },
    [toast],
  );

  const close = (v: boolean) => {
    dialog?.resolve(v);
    setDialog(null);
  };

  return (
    <Ctx.Provider value={{ toast, confirm, run }}>
      {children}

      <div className="pointer-events-none fixed right-4 bottom-4 z-50 flex w-96 max-w-[calc(100vw-2rem)] flex-col gap-2">
        <AnimatePresence>
          {toasts.map((toastItem) => {
            const I = ICON[toastItem.kind];
            return (
              <motion.div
                key={toastItem.id}
                layout
                initial={{ opacity: 0, x: 40 }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: 40 }}
                className="pointer-events-auto flex items-start gap-3 rounded-xl border border-(--color-line-strong) bg-(--color-surface-2)/95 p-3.5 text-sm shadow-2xl backdrop-blur"
              >
                <I size={18} className={`mt-0.5 shrink-0 ${COLOR[toastItem.kind]}`} />
                <span className="flex-1 leading-relaxed">{t(toastItem.text)}</span>
                <button onClick={() => setToasts((x) => x.filter((y) => y.id !== toastItem.id))} className="text-(--color-faint) hover:text-white">
                  <X size={14} />
                </button>
              </motion.div>
            );
          })}
        </AnimatePresence>
      </div>

      <AnimatePresence>
        {dialog && (
          <motion.div
            className="fixed inset-0 z-50 grid place-items-center bg-black/60 p-4 backdrop-blur-sm"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            onClick={() => close(false)}
          >
            <motion.div
              initial={{ scale: 0.96, y: 8 }}
              animate={{ scale: 1, y: 0 }}
              exit={{ scale: 0.96, y: 8 }}
              onClick={(e) => e.stopPropagation()}
              className="max-h-[85vh] w-full max-w-lg overflow-y-auto rounded-2xl border border-(--color-line-strong) bg-(--color-surface-2) p-6 shadow-2xl"
            >
              <h3 className="mb-3 text-lg font-bold">{dialog.title}</h3>
              <div className="mb-6 text-sm leading-relaxed text-(--color-muted)">{dialog.body}</div>
              <div className="flex justify-end gap-2">
                <Button onClick={() => close(false)}>{t("Cancel")}</Button>
                <Button variant={dialog.danger ? "danger" : "primary"} onClick={() => close(true)}>
                  {dialog.confirmLabel ?? t("Confirm")}
                </Button>
              </div>
            </motion.div>
          </motion.div>
        )}
      </AnimatePresence>
    </Ctx.Provider>
  );
}

/** Large modal for extensive content (e.g. analysis results). */
export function Modal({ open, onClose, title, children, wide }: { open: boolean; onClose: () => void; title: string; children: ReactNode; wide?: boolean }) {
  return (
    <AnimatePresence>
      {open && (
        <motion.div className="fixed inset-0 z-40 grid place-items-center bg-black/60 p-4 backdrop-blur-sm" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
          <motion.div
            initial={{ scale: 0.97, y: 10 }}
            animate={{ scale: 1, y: 0 }}
            exit={{ scale: 0.97, y: 10 }}
            className={`flex max-h-[90vh] w-full flex-col rounded-2xl border border-(--color-line-strong) bg-(--color-surface-2) shadow-2xl ${wide ? "max-w-4xl" : "max-w-xl"}`}
          >
            <header className="flex items-center justify-between border-b border-(--color-line) px-6 py-4">
              <h3 className="text-lg font-bold">{title}</h3>
              <button onClick={onClose} className="rounded-md p-1 text-(--color-muted) hover:bg-white/5 hover:text-white" aria-label={t("Close")}>
                <X size={18} />
              </button>
            </header>
            <div className="overflow-y-auto p-6">{children}</div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
