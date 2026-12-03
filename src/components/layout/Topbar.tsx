import { useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Bell, PanelLeft, Search, Settings } from "lucide-react";
import { MODULES, type ModuleId } from "../../lib/modules";

export interface AppNotice {
  id: string;
  level: "info" | "warn" | "error";
  text: string;
}

export function Topbar({
  onNavigate, onToggleSidebar, notices, backendOk, monitoringPaused, sessionLabel,
}: {
  onNavigate: (id: ModuleId) => void;
  onToggleSidebar: () => void;
  notices: AppNotice[];
  backendOk: boolean | null;
  monitoringPaused: boolean;
  sessionLabel: string | null;
}) {
  const [q, setQ] = useState("");
  const [openNotices, setOpenNotices] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  // Echte Suche über Module und deren Funktionen.
  const results = useMemo(() => {
    const s = q.trim().toLowerCase();
    if (!s) return [];
    return MODULES.filter((m) =>
      [m.label, m.summary, ...m.keywords].some((t) => t.toLowerCase().includes(s)),
    ).slice(0, 6);
  }, [q]);

  const status =
    backendOk === null
      ? { color: "bg-white/30", label: "Verbinde…" }
      : !backendOk
        ? { color: "bg-red-400", label: "Backend nicht verbunden" }
        : monitoringPaused
          ? { color: "bg-emerald-400", label: "Verbunden" }
          : { color: "bg-emerald-400", label: "Verbunden · Monitoring aktiv" };

  return (
    <header className="relative z-20 flex h-14 shrink-0 items-center gap-4 border-b border-(--color-line) bg-(--color-surface)/70 px-4 backdrop-blur-xl">
      <button onClick={onToggleSidebar} className="rounded-md p-1.5 text-(--color-muted) hover:bg-white/5 hover:text-white" aria-label="Sidebar umschalten">
        <PanelLeft size={18} />
      </button>

      <div className="flex items-center gap-2 select-none">
        <div className="grid h-7 w-7 place-items-center rounded-lg bg-linear-to-br from-violet-500 to-cyan-400 shadow-(--shadow-glow-violet)">
          <span className="text-xs font-black text-black">N</span>
        </div>
        <span className="hidden text-sm font-bold tracking-[0.2em] sm:inline">
          NEXUS <span className="text-gradient">TWEAKS</span>
        </span>
      </div>

      <div className="relative mx-auto w-full max-w-md">
        <Search size={15} className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-(--color-faint)" />
        <input
          ref={inputRef}
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Module & Funktionen durchsuchen…"
          className="h-9 w-full rounded-lg border border-(--color-line) bg-black/30 pr-3 pl-9 text-sm outline-none placeholder:text-(--color-faint) focus:border-violet-400/40"
        />
        <AnimatePresence>
          {results.length > 0 && (
            <motion.ul
              initial={{ opacity: 0, y: -4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -4 }}
              className="absolute top-11 right-0 left-0 overflow-hidden rounded-lg border border-(--color-line-strong) bg-(--color-surface-2) shadow-2xl"
            >
              {results.map((m) => (
                <li key={m.id}>
                  <button
                    onClick={() => {
                      onNavigate(m.id);
                      setQ("");
                    }}
                    className="flex w-full items-center gap-3 px-3 py-2 text-left text-sm hover:bg-white/5"
                  >
                    <m.icon size={15} className="text-violet-300" />
                    <span className="flex-1">{m.label}</span>
                    <span className="truncate text-xs text-(--color-faint)">{m.summary}</span>
                  </button>
                </li>
              ))}
            </motion.ul>
          )}
        </AnimatePresence>
      </div>

      {sessionLabel && (
        <button onClick={() => onNavigate("quick")} className="hidden items-center gap-2 rounded-full border border-violet-400/40 bg-violet-500/15 px-3 py-1 text-xs font-semibold text-violet-100 md:flex">
          <span className="h-2 w-2 animate-pulse rounded-full bg-violet-300" /> {sessionLabel}
        </button>
      )}

      <div className="hidden items-center gap-2 text-xs text-(--color-muted) md:flex" title={status.label}>
        <span className={`h-2 w-2 rounded-full ${status.color}`} />
        <span className="hidden lg:inline">{status.label}</span>
      </div>

      <div className="relative">
        <button
          onClick={() => setOpenNotices((o) => !o)}
          className="relative rounded-md p-1.5 text-(--color-muted) hover:bg-white/5 hover:text-white"
          aria-label="Benachrichtigungen"
        >
          <Bell size={18} />
          {notices.length > 0 && (
            <span className="absolute -top-0.5 -right-0.5 grid h-4 min-w-4 place-items-center rounded-full bg-violet-500 px-1 text-[10px] font-bold text-white">
              {notices.length}
            </span>
          )}
        </button>
        <AnimatePresence>
          {openNotices && (
            <motion.div
              initial={{ opacity: 0, y: -4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -4 }}
              className="absolute top-10 right-0 w-80 rounded-lg border border-(--color-line-strong) bg-(--color-surface-2) p-2 shadow-2xl"
            >
              {notices.length === 0 ? (
                <p className="p-3 text-sm text-(--color-muted)">Keine Benachrichtigungen.</p>
              ) : (
                notices.map((n) => (
                  <p
                    key={n.id}
                    className={`rounded-md p-2.5 text-sm ${n.level === "error" ? "text-red-300" : n.level === "warn" ? "text-amber-200" : "text-(--color-text)"}`}
                  >
                    {n.text}
                  </p>
                ))
              )}
            </motion.div>
          )}
        </AnimatePresence>
      </div>

      <button onClick={() => onNavigate("settings")} className="rounded-md p-1.5 text-(--color-muted) hover:bg-white/5 hover:text-white" aria-label="Einstellungen">
        <Settings size={18} />
      </button>
    </header>
  );
}
