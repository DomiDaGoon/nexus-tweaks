import { t } from "../../lib/i18n";
import { motion } from "framer-motion";
import { MODULES, type ModuleId } from "../../lib/modules";

export function Sidebar({
  active, onSelect, collapsed,
}: {
  active: ModuleId;
  onSelect: (id: ModuleId) => void;
  collapsed: boolean;
}) {
  return (
    <nav
      className={`flex shrink-0 flex-col border-r border-(--color-line) bg-(--color-surface)/70 py-4 backdrop-blur-xl transition-[width] duration-200 ${
        collapsed ? "w-[68px]" : "w-60"
      }`}
      aria-label={t("Main navigation")}
    >
      <ul className="flex flex-1 flex-col gap-0.5 overflow-y-auto px-2">
        {MODULES.map((m) => {
          const isActive = m.id === active;
          const Icon = m.icon;
          return (
            <li key={m.id}>
              <button
                onClick={() => onSelect(m.id)}
                title={collapsed ? t(m.label) : undefined}
                className={`group relative flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-sm transition-colors ${
                  isActive ? "text-white" : "text-(--color-muted) hover:bg-white/[0.04] hover:text-(--color-text)"
                }`}
              >
                {isActive && (
                  <motion.span
                    layoutId="nav-active"
                    className="absolute inset-0 rounded-lg border border-violet-400/25 bg-linear-to-r from-violet-500/15 to-cyan-400/5"
                    transition={{ type: "spring", stiffness: 500, damping: 40 }}
                  />
                )}
                <Icon size={18} className={`relative shrink-0 ${isActive ? "text-violet-300" : ""}`} />
                {!collapsed && <span className="relative flex-1 truncate text-left">{t(m.label)}</span>}
                {!collapsed && m.status === "partial" && (
                  <span className="relative h-1.5 w-1.5 rounded-full bg-amber-300/70" title={m.limits ? t(m.limits) : t("With limitations")} />
                )}
              </button>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
