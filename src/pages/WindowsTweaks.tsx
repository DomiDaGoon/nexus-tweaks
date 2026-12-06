import { t } from "../lib/i18n";
import { useMemo, useState } from "react";
import { ChevronDown, Plus, Search, ShieldAlert, SlidersHorizontal, Star, Undo2, Zap } from "lucide-react";
import { AnimatePresence, motion } from "framer-motion";
import { api, type Tweak } from "../lib/ipc";
import { ACTIVATION, BENEFIT, CATEGORY_LABEL, useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Tabs, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const STATUS: Record<string, { label: string; color: string }> = {
  optimized: { label: t("Optimized"), color: "green" },
  default: { label: t("Windows default"), color: "gray" },
  custom: { label: t("Custom"), color: "amber" },
  unknown: { label: t("Not readable"), color: "red" },
};

export function WindowsTweaks() {
  const [tab, setTab] = useState<"tweaks" | "power" | "startup">("tweaks");
  return (
    <div className="mx-auto max-w-6xl">
      <PageHeader title="Windows Tweaks" subtitle={t("Every tweak shows current state, recommendation, effect and downsides – with Apply and Undo.")} icon={<SlidersHorizontal size={20} />} />
      <Tabs tabs={[{ id: "tweaks", label: "Tweaks" }, { id: "power", label: t("Power plans") }, { id: "startup", label: "Autostart" }]} active={tab} onChange={setTab} />
      {tab === "tweaks" && <TweakList />}
      {tab === "power" && <PowerPlans />}
      {tab === "startup" && <Startup />}
    </div>
  );
}

function TweakList() {
  const { settings, setSettings } = useApp();
  const fb = useFeedback();
  const { data, error, loading, set } = useLoad(() => api.listTweaks());
  const [q, setQ] = useState("");
  const [cat, setCat] = useState<string>("all");
  const [onlyFav, setOnlyFav] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const favs = settings?.favorites ?? [];

  const list = useMemo(() => {
    const s = q.trim().toLowerCase();
    return (data ?? []).filter(
      (tw) => (cat === "all" || tw.category === cat) && (!onlyFav || favs.includes(tw.id)) && (!s || `${tw.name} ${tw.description} ${tw.technical} ${t(tw.name)} ${t(tw.description)}`.toLowerCase().includes(s)),
    );
  }, [data, q, cat, onlyFav, favs]);

  const replace = (tw: Tweak) => set((data ?? []).map((x) => (x.id === tw.id ? tw : x)));

  const apply = async (tw: Tweak) => {
    if (tw.needsAdmin) {
      const ok = await fb.confirm({
        title: t("Admin rights required"),
        body: t("“{n}” changes a system-wide key (HKLM). Windows will ask for your confirmation via UAC. The old value is backed up first.", { n: t(tw.name) }),
        confirmLabel: t("Continue"),
      });
      if (!ok) return;
    }
    setBusy(tw.id);
    const r = await fb.run(() => api.applyTweak(tw.id), t("“{n}” applied. {a}.", { n: t(tw.name), a: ACTIVATION[tw.activation] ?? "" }));
    if (r) replace(r);
    setBusy(null);
  };
  const undo = async (tw: Tweak) => {
    setBusy(tw.id);
    const r = await fb.run(() => api.undoTweak(tw.id), t("“{n}” undone.", { n: t(tw.name) }));
    if (r) replace(r);
    setBusy(null);
  };
  const reset = async (tw: Tweak) => {
    setBusy(tw.id);
    const r = await fb.run(() => api.resetTweak(tw.id), t("“{n}” set to Windows default.", { n: t(tw.name) }));
    if (r) replace(r);
    setBusy(null);
  };
  const fav = async (id: string) => {
    const f = await fb.run(() => api.toggleFavorite(id));
    if (f && settings) setSettings({ ...settings, favorites: f });
  };

  const counts = useMemo(() => {
    const d = data ?? [];
    return { total: d.length, optimized: d.filter((tw) => tw.status === "optimized").length };
  }, [data]);

  return (
    <>
      <div className="mb-4 flex flex-wrap items-center gap-3">
        <div className="relative min-w-60 flex-1">
          <Search size={15} className="absolute top-1/2 left-3 -translate-y-1/2 text-(--color-faint)" />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder={t("Search tweaks…")}
            className="h-9 w-full rounded-lg border border-(--color-line) bg-black/30 pr-3 pl-9 text-sm outline-none focus:border-violet-400/40" />
        </div>
        <select value={cat} onChange={(e) => setCat(e.target.value)} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm">
          <option value="all">{t("All categories")}</option>
          {Object.entries(CATEGORY_LABEL).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
        </select>
        <label className="flex items-center gap-2 text-sm text-(--color-muted)"><Toggle checked={onlyFav} onChange={setOnlyFav} label={t("Favourites only")} /> {t("Favourites")}</label>
        {data && <span className="text-sm text-(--color-faint)">{counts.optimized}/{counts.total} {t("optimized")}</span>}
      </div>
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner label={t("Reading current values from the registry and power options…")} />}
      <div className="space-y-2.5">
        {list.map((tw) => <TweakRow key={tw.id} tw={tw} fav={favs.includes(tw.id)} busy={busy === tw.id} onApply={apply} onUndo={undo} onReset={reset} onFav={fav} />)}
        {data && list.length === 0 && <Empty>{t("No tweaks found.")}</Empty>}
      </div>
    </>
  );
}

function TweakRow({ tw, fav, busy, onApply, onUndo, onReset, onFav }: {
  tw: Tweak; fav: boolean; busy: boolean; onApply: (tw: Tweak) => void; onUndo: (tw: Tweak) => void; onReset: (tw: Tweak) => void; onFav: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const st = STATUS[tw.status]!;
  return (
    <div className="glass overflow-hidden">
      <div className="flex flex-wrap items-center gap-3 p-4">
        <button onClick={() => onFav(tw.id)} className={fav ? "text-amber-300" : "text-(--color-faint) hover:text-amber-200"} aria-label={t("Favourite")}>
          <Star size={16} fill={fav ? "currentColor" : "none"} />
        </button>
        <button onClick={() => setOpen((o) => !o)} className="min-w-0 flex-1 text-left">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-semibold">{t(tw.name)}</span>
            <Pill color={st.color}>{st.label}</Pill>
            <Pill color={BENEFIT[tw.benefit]?.color}>{BENEFIT[tw.benefit]?.label}</Pill>
            <Pill>{CATEGORY_LABEL[tw.category]}</Pill>
            {tw.needsAdmin && <Pill color="amber" title={t("Needs UAC confirmation")}><ShieldAlert size={10} /> Admin</Pill>}
          </div>
          <p className="mt-0.5 truncate text-sm text-(--color-muted)">{t(tw.description)}</p>
        </button>
        <div className="flex items-center gap-2">
          {tw.status !== "optimized" && <Button size="sm" variant="primary" icon={<Zap size={12} />} busy={busy} onClick={() => onApply(tw)}>Apply</Button>}
          {tw.undoable && <Button size="sm" icon={<Undo2 size={12} />} busy={busy} onClick={() => onUndo(tw)}>Undo</Button>}
          <button onClick={() => setOpen((o) => !o)} className="rounded p-1 text-(--color-muted) hover:bg-white/5" aria-label="Details">
            <ChevronDown size={16} className={`transition-transform ${open ? "rotate-180" : ""}`} />
          </button>
        </div>
      </div>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div initial={{ height: 0 }} animate={{ height: "auto" }} exit={{ height: 0 }} className="overflow-hidden">
            <div className="grid gap-4 border-t border-(--color-line) p-4 text-sm md:grid-cols-2">
              <div className="space-y-3">
                <Detail label={t("Technical explanation")} text={t(tw.technical)} />
                <Detail label={t("Expected effect")} text={t(tw.effect)} />
                <Detail label={t("Possible downsides")} text={t(tw.downsides)} />
                <p className="text-xs text-(--color-faint)">{ACTIVATION[tw.activation]}</p>
              </div>
              <div>
                <p className="mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">{t("Values")}</p>
                <div className="space-y-2">
                  {tw.assigns.map((a) => (
                    <div key={a.target} className="rounded-lg bg-black/25 p-2.5 font-mono text-xs">
                      <p className="mb-1 break-all text-(--color-muted)">{t(a.target)}</p>
                      <p>{t("Current:")} <span className="text-white">{t(a.current)}</span> · {t("Recommended:")} <span className="text-emerald-300">{t(a.optimized)}</span> · {t("Default:")} <span className="text-(--color-faint)">{t(a.default)}</span></p>
                    </div>
                  ))}
                </div>
                {tw.error && <p className="mt-2 text-xs text-red-300">{t(tw.error)}</p>}
                {tw.status !== "default" && tw.status !== "unknown" && (
                  <Button size="sm" className="mt-3" busy={busy} onClick={() => onReset(tw)}>{t("Set to Windows default")}</Button>
                )}
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

function Detail({ label, text }: { label: string; text: string }) {
  return (
    <div>
      <p className="text-xs font-semibold tracking-wider text-(--color-muted) uppercase">{label}</p>
      <p className="mt-0.5 leading-relaxed">{text}</p>
    </div>
  );
}

function PowerPlans() {
  const fb = useFeedback();
  const { data, error, loading, set } = useLoad(() => api.listPowerPlans());
  const [busy, setBusy] = useState<string | null>(null);
  const activate = async (guid: string, name: string) => {
    setBusy(guid);
    const r = await fb.run(() => api.setPowerPlan(guid), t("Power plan “{n}” active.", { n: name }));
    if (r) set(r);
    setBusy(null);
  };
  const add = async (kind: "ultimate" | "high") => {
    setBusy(kind);
    const r = await fb.run(() => api.addPowerPlan(kind), t("Power plan added."));
    if (r) set(r);
    setBusy(null);
  };
  return (
    <div className="space-y-4">
      <InfoNote>
        {t("“High performance” and “Ultimate Performance” keep the CPU and devices in fast states – more power draw and heat, less battery life on laptops. The switch is logged in the Restore Center.")}
      </InfoNote>
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner />}
      <div className="grid gap-3 md:grid-cols-2">
        {data?.map((p) => (
          <Card key={p.guid}>
            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <p className="font-semibold">{p.name}</p>
                <p className="truncate font-mono text-xs text-(--color-faint)">{p.guid}</p>
              </div>
              {p.active ? <Pill color="green">{t("Active")}</Pill> : <Button size="sm" busy={busy === p.guid} onClick={() => activate(p.guid, p.name)}>{t("Activate")}</Button>}
            </div>
          </Card>
        ))}
      </div>
      <div className="flex flex-wrap gap-2">
        <Button icon={<Plus size={14} />} busy={busy === "high"} onClick={() => add("high")}>{t("Add “High performance” (if hidden)")}</Button>
        <Button icon={<Plus size={14} />} busy={busy === "ultimate"} onClick={() => add("ultimate")}>{t("Add “Ultimate Performance”")}</Button>
      </div>
    </div>
  );
}

function Startup() {
  const fb = useFeedback();
  const { data, error, loading, set } = useLoad(() => api.listStartup());
  const [busy, setBusy] = useState<string | null>(null);
  const toggle = async (id: string, name: string, enabled: boolean, admin: boolean) => {
    if (admin) {
      const ok = await fb.confirm({ title: t("Admin rights required"), body: t("“{n}” is registered for all users. Windows will ask for confirmation via UAC.", { n: name }), confirmLabel: t("Continue") });
      if (!ok) return;
    }
    setBusy(id);
    const r = await fb.run(() => api.setStartup(id, enabled), t(enabled ? "“{n}” enabled." : "“{n}” disabled.", { n: name }));
    if (r) set(r);
    setBusy(null);
  };
  const enabled = data?.filter((e) => e.enabled).length ?? 0;
  return (
    <div className="space-y-3">
      <InfoNote>{t("Entries are only disabled like in Task Manager, never deleted. Takes effect at the next sign-in.")} {data && t("{a} of {b} active.", { a: enabled, b: data.length })}</InfoNote>
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner />}
      <div className="glass divide-y divide-(--color-line)">
        {data?.map((e) => (
          <div key={e.id} className="flex items-center gap-4 px-4 py-3">
            <div className="min-w-0 flex-1">
              <p className="font-medium">{e.name} {e.needsAdmin && <Pill color="amber">Admin</Pill>}</p>
              <p className="truncate text-xs text-(--color-faint)" title={e.command}>{t(e.sourceLabel)} · {e.command}</p>
            </div>
            <Toggle checked={e.enabled} disabled={busy === e.id} onChange={(v) => toggle(e.id, e.name, v, e.needsAdmin)} label={e.name} />
          </div>
        ))}
        {data?.length === 0 && <Empty>{t("No startup entries found.")}</Empty>}
      </div>
    </div>
  );
}
