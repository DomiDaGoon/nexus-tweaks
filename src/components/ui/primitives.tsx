import { t } from "../../lib/i18n";
import type { ReactNode } from "react";
import { motion } from "framer-motion";
import { Loader2 } from "lucide-react";
import { NA } from "../../lib/format";

export function Card({
  title, icon, action, children, className = "",
}: { title?: string; icon?: ReactNode; action?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <motion.section
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.25, ease: "easeOut" }}
      className={`glass p-5 transition-colors hover:border-(--color-line-strong) ${className}`}
    >
      {(title || action) && (
        <header className="mb-4 flex flex-wrap items-center justify-between gap-3">
          <h2 className="flex items-center gap-2 text-sm font-semibold tracking-wide text-(--color-muted) uppercase">
            {icon}
            {title}
          </h2>
          {action}
        </header>
      )}
      {children}
    </motion.section>
  );
}

export function PageHeader({ title, subtitle, icon, action }: { title: string; subtitle?: string; icon?: ReactNode; action?: ReactNode }) {
  return (
    <div className="mb-5 flex flex-wrap items-end justify-between gap-4">
      <div className="flex items-center gap-3">
        {icon && <div className="grid h-11 w-11 place-items-center rounded-xl border border-violet-400/25 bg-violet-500/10 text-violet-300">{icon}</div>}
        <div>
          <h1 className="text-xl font-bold">{title}</h1>
          {subtitle && <p className="text-sm text-(--color-muted)">{subtitle}</p>}
        </div>
      </div>
      {action}
    </div>
  );
}

type Variant = "primary" | "ghost" | "danger" | "subtle";
const BTN: Record<Variant, string> = {
  primary: "border-violet-400/40 bg-linear-to-r from-violet-600/60 to-cyan-500/40 text-white hover:from-violet-500/70 hover:to-cyan-400/50 shadow-(--shadow-glow-violet)",
  ghost: "border-(--color-line-strong) bg-white/[0.03] text-(--color-text) hover:bg-white/[0.07]",
  danger: "border-red-400/30 bg-red-500/10 text-red-200 hover:bg-red-500/20",
  subtle: "border-transparent bg-transparent text-(--color-muted) hover:bg-white/5 hover:text-white",
};

export function Button({
  children, onClick, variant = "ghost", disabled, busy, icon, title, size = "md", className = "",
}: {
  children?: ReactNode; onClick?: () => void; variant?: Variant; disabled?: boolean; busy?: boolean;
  icon?: ReactNode; title?: string; size?: "sm" | "md" | "lg"; className?: string;
}) {
  const sz = size === "sm" ? "px-2.5 py-1 text-xs" : size === "lg" ? "px-6 py-3 text-sm font-bold tracking-wider" : "px-3.5 py-2 text-sm";
  return (
    <button
      onClick={onClick}
      disabled={disabled || busy}
      title={title}
      className={`inline-flex items-center justify-center gap-2 rounded-lg border font-medium transition-all disabled:cursor-not-allowed disabled:opacity-40 ${sz} ${BTN[variant]} ${className}`}
    >
      {busy ? <Loader2 size={14} className="animate-spin" /> : icon}
      {children}
    </button>
  );
}

export function Toggle({ checked, onChange, disabled, label }: { checked: boolean; onChange: (v: boolean) => void; disabled?: boolean; label?: string }) {
  return (
    <button
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative h-6 w-11 shrink-0 rounded-full border transition-colors disabled:opacity-40 ${
        checked ? "border-violet-400/50 bg-violet-500/60" : "border-(--color-line-strong) bg-white/5"
      }`}
    >
      <motion.span
        className="absolute top-0.5 h-4.5 w-4.5 rounded-full bg-white shadow"
        animate={{ left: checked ? 22 : 3 }}
        transition={{ type: "spring", stiffness: 500, damping: 35 }}
      />
    </button>
  );
}

export function Tabs<T extends string>({ tabs, active, onChange }: { tabs: Array<{ id: T; label: string; count?: number }>; active: T; onChange: (t: T) => void }) {
  return (
    <div className="mb-4 flex flex-wrap gap-1 rounded-xl border border-(--color-line) bg-black/20 p-1">
      {tabs.map((t) => (
        <button
          key={t.id}
          onClick={() => onChange(t.id)}
          className={`relative rounded-lg px-3.5 py-1.5 text-sm transition-colors ${active === t.id ? "text-white" : "text-(--color-muted) hover:text-white"}`}
        >
          {active === t.id && <motion.span layoutId="tab-active" className="absolute inset-0 rounded-lg bg-white/[0.08]" />}
          <span className="relative">
            {t.label}
            {t.count != null && <span className="ml-1.5 text-xs text-(--color-faint)">{t.count}</span>}
          </span>
        </button>
      ))}
    </div>
  );
}

const PILL: Record<string, string> = {
  violet: "bg-violet-400/10 text-violet-200 border-violet-400/25",
  cyan: "bg-cyan-400/10 text-cyan-200 border-cyan-400/25",
  green: "bg-emerald-400/10 text-emerald-300 border-emerald-400/25",
  amber: "bg-amber-400/10 text-amber-200 border-amber-400/25",
  red: "bg-red-400/10 text-red-300 border-red-400/25",
  gray: "bg-white/5 text-(--color-muted) border-white/10",
};

export function Pill({ children, color = "gray", title }: { children: ReactNode; color?: keyof typeof PILL | string; title?: string }) {
  return (
    <span title={title} className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-semibold tracking-wider whitespace-nowrap uppercase ${PILL[color] ?? PILL.gray}`}>
      {children}
    </span>
  );
}

export function Value({ value, reason, className = "" }: { value: string | null; reason?: string; className?: string }) {
  if (value == null || value === NA) {
    return (
      <span className={`text-(--color-faint) italic ${className}`} title={reason ?? t("Value could not be determined")}>
        {NA}
      </span>
    );
  }
  return <span className={className}>{value}</span>;
}

export function Row({ label, value, reason, action }: { label: string; value: string | null; reason?: string; action?: ReactNode }) {
  return (
    <div className="flex items-baseline justify-between gap-4 border-b border-(--color-line) py-2 last:border-0">
      <span className="shrink-0 text-sm text-(--color-muted)">{label}</span>
      <span className="flex min-w-0 items-center gap-2">
        <Value value={value} reason={reason} className="truncate text-right text-sm font-medium" />
        {action}
      </span>
    </div>
  );
}

export function Meter({ value, accent = "violet" }: { value: number | null; accent?: "violet" | "cyan" | "red" }) {
  const v = value == null ? 0 : Math.max(0, Math.min(100, value));
  const color = accent === "violet" ? "from-violet-500 to-fuchsia-400" : accent === "red" ? "from-red-500 to-orange-400" : "from-cyan-400 to-sky-400";
  return (
    <div className="h-1.5 w-full overflow-hidden rounded-full bg-white/5">
      <motion.div className={`h-full rounded-full bg-linear-to-r ${color}`} animate={{ width: `${v}%` }} transition={{ duration: 0.4, ease: "easeOut" }} />
    </div>
  );
}

export function Skeleton({ className = "" }: { className?: string }) {
  return <div className={`animate-pulse rounded-md bg-white/5 ${className}`} />;
}

export function Spinner({ label }: { label?: string }) {
  return (
    <div className="flex items-center gap-3 py-6 text-sm text-(--color-muted)">
      <Loader2 size={18} className="animate-spin text-violet-300" />
      {label ?? t("Loading…")}
    </div>
  );
}

export function ErrorNote({ message }: { message: string }) {
  return <div className="rounded-lg border border-red-400/20 bg-red-400/5 px-3 py-2 text-sm text-red-300">{t(message)}</div>;
}

export function InfoNote({ children, tone = "info" }: { children: ReactNode; tone?: "info" | "warn" }) {
  const c = tone === "warn" ? "border-amber-300/20 bg-amber-300/5 text-amber-100/90" : "border-cyan-300/15 bg-cyan-300/5 text-cyan-50/80";
  return <div className={`rounded-lg border px-3.5 py-2.5 text-sm leading-relaxed ${c}`}>{children}</div>;
}

export function Empty({ children }: { children: ReactNode }) {
  return <p className="py-6 text-center text-sm text-(--color-faint)">{children}</p>;
}
