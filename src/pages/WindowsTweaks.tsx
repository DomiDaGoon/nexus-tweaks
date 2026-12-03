import { useMemo, useState } from "react";
import { ChevronDown, Plus, Search, ShieldAlert, SlidersHorizontal, Star, Undo2, Zap } from "lucide-react";
import { AnimatePresence, motion } from "framer-motion";
import { api, type Tweak } from "../lib/ipc";
import { ACTIVATION, BENEFIT, CATEGORY_LABEL, useApp } from "../lib/app-context";
import { useLoad } from "../hooks/useLoad";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Tabs, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

const STATUS: Record<string, { label: string; color: string }> = {
  optimized: { label: "Optimiert", color: "green" },
  default: { label: "Windows-Standard", color: "gray" },
  custom: { label: "Abweichend", color: "amber" },
  unknown: { label: "Nicht lesbar", color: "red" },
};

export function WindowsTweaks() {
  const [tab, setTab] = useState<"tweaks" | "power" | "startup">("tweaks");
  return (
    <div className="mx-auto max-w-6xl">
      <PageHeader title="Windows Tweaks" subtitle="Jeder Tweak zeigt Ist-Zustand, Empfehlung, Wirkung und Nachteile – mit Apply und Undo." icon={<SlidersHorizontal size={20} />} />
      <Tabs tabs={[{ id: "tweaks", label: "Tweaks" }, { id: "power", label: "Energieschemata" }, { id: "startup", label: "Autostart" }]} active={tab} onChange={setTab} />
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
      (t) => (cat === "all" || t.category === cat) && (!onlyFav || favs.includes(t.id)) && (!s || `${t.name} ${t.description} ${t.technical}`.toLowerCase().includes(s)),
    );
  }, [data, q, cat, onlyFav, favs]);

  const replace = (t: Tweak) => set((data ?? []).map((x) => (x.id === t.id ? t : x)));

  const apply = async (t: Tweak) => {
    if (t.needsAdmin) {
      const ok = await fb.confirm({
        title: "Adminrechte erforderlich",
        body: <>„{t.name}“ ändert einen systemweiten Schlüssel (HKLM). Windows fragt gleich per UAC nach deiner Bestätigung. Der alte Wert wird vorher gesichert.</>,
        confirmLabel: "Fortfahren",
      });
      if (!ok) return;
    }
    setBusy(t.id);
    const r = await fb.run(() => api.applyTweak(t.id), `„${t.name}“ angewendet. ${ACTIVATION[t.activation]}.`);
    if (r) replace(r);
    setBusy(null);
  };
  const undo = async (t: Tweak) => {
    setBusy(t.id);
    const r = await fb.run(() => api.undoTweak(t.id), `„${t.name}“ rückgängig gemacht.`);
    if (r) replace(r);
    setBusy(null);
  };
  const reset = async (t: Tweak) => {
    setBusy(t.id);
    const r = await fb.run(() => api.resetTweak(t.id), `„${t.name}“ auf Windows-Standard gesetzt.`);
    if (r) replace(r);
    setBusy(null);
  };
  const fav = async (id: string) => {
    const f = await fb.run(() => api.toggleFavorite(id));
    if (f && settings) setSettings({ ...settings, favorites: f });
  };

  const counts = useMemo(() => {
    const d = data ?? [];
    return { total: d.length, optimized: d.filter((t) => t.status === "optimized").length };
  }, [data]);

  return (
    <>
      <div className="mb-4 flex flex-wrap items-center gap-3">
        <div className="relative min-w-60 flex-1">
          <Search size={15} className="absolute top-1/2 left-3 -translate-y-1/2 text-(--color-faint)" />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Tweaks durchsuchen…"
            className="h-9 w-full rounded-lg border border-(--color-line) bg-black/30 pr-3 pl-9 text-sm outline-none focus:border-violet-400/40" />
        </div>
        <select value={cat} onChange={(e) => setCat(e.target.value)} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm">
          <option value="all">Alle Kategorien</option>
          {Object.entries(CATEGORY_LABEL).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
        </select>
        <label className="flex items-center gap-2 text-sm text-(--color-muted)"><Toggle checked={onlyFav} onChange={setOnlyFav} label="Nur Favoriten" /> Favoriten</label>
        {data && <span className="text-sm text-(--color-faint)">{counts.optimized}/{counts.total} optimiert</span>}
      </div>
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner label="Lese aktuelle Werte aus Registry und Energieoptionen…" />}
      <div className="space-y-2.5">
        {list.map((t) => <TweakRow key={t.id} t={t} fav={favs.includes(t.id)} busy={busy === t.id} onApply={apply} onUndo={undo} onReset={reset} onFav={fav} />)}
        {data && list.length === 0 && <Empty>Keine Tweaks gefunden.</Empty>}
      </div>
    </>
  );
}

function TweakRow({ t, fav, busy, onApply, onUndo, onReset, onFav }: {
  t: Tweak; fav: boolean; busy: boolean; onApply: (t: Tweak) => void; onUndo: (t: Tweak) => void; onReset: (t: Tweak) => void; onFav: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const st = STATUS[t.status]!;
  return (
    <div className="glass overflow-hidden">
      <div className="flex flex-wrap items-center gap-3 p-4">
        <button onClick={() => onFav(t.id)} className={fav ? "text-amber-300" : "text-(--color-faint) hover:text-amber-200"} aria-label="Favorit">
          <Star size={16} fill={fav ? "currentColor" : "none"} />
        </button>
        <button onClick={() => setOpen((o) => !o)} className="min-w-0 flex-1 text-left">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-semibold">{t.name}</span>
            <Pill color={st.color}>{st.label}</Pill>
            <Pill color={BENEFIT[t.benefit]?.color}>{BENEFIT[t.benefit]?.label}</Pill>
            <Pill>{CATEGORY_LABEL[t.category]}</Pill>
            {t.needsAdmin && <Pill color="amber" title="Benötigt UAC-Bestätigung"><ShieldAlert size={10} /> Admin</Pill>}
          </div>
          <p className="mt-0.5 truncate text-sm text-(--color-muted)">{t.description}</p>
        </button>
        <div className="flex items-center gap-2">
          {t.status !== "optimized" && <Button size="sm" variant="primary" icon={<Zap size={12} />} busy={busy} onClick={() => onApply(t)}>Apply</Button>}
          {t.undoable && <Button size="sm" icon={<Undo2 size={12} />} busy={busy} onClick={() => onUndo(t)}>Undo</Button>}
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
                <Detail label="Technische Erklärung" text={t.technical} />
                <Detail label="Erwartete Auswirkung" text={t.effect} />
                <Detail label="Mögliche Nachteile" text={t.downsides} />
                <p className="text-xs text-(--color-faint)">{ACTIVATION[t.activation]}</p>
              </div>
              <div>
                <p className="mb-2 text-xs font-semibold tracking-wider text-(--color-muted) uppercase">Werte</p>
                <div className="space-y-2">
                  {t.assigns.map((a) => (
                    <div key={a.target} className="rounded-lg bg-black/25 p-2.5 font-mono text-xs">
                      <p className="mb-1 break-all text-(--color-muted)">{a.target}</p>
                      <p>Aktuell: <span className="text-white">{a.current}</span> · Empfohlen: <span className="text-emerald-300">{a.optimized}</span> · Standard: <span className="text-(--color-faint)">{a.default}</span></p>
                    </div>
                  ))}
                </div>
                {t.error && <p className="mt-2 text-xs text-red-300">{t.error}</p>}
                {t.status !== "default" && t.status !== "unknown" && (
                  <Button size="sm" className="mt-3" busy={busy} onClick={() => onReset(t)}>Auf Windows-Standard setzen</Button>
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
    const r = await fb.run(() => api.setPowerPlan(guid), `Energieschema „${name}“ aktiv.`);
    if (r) set(r);
    setBusy(null);
  };
  const add = async (kind: "ultimate" | "high") => {
    setBusy(kind);
    const r = await fb.run(() => api.addPowerPlan(kind), "Energieschema hinzugefügt.");
    if (r) set(r);
    setBusy(null);
  };
  return (
    <div className="space-y-4">
      <InfoNote>
        „Höchstleistung“ und „Ultimative Leistung“ halten CPU und Geräte in schnellen Zuständen – mehr Verbrauch und Wärme, auf Laptops weniger Akkulaufzeit.
        Der Wechsel wird im Restore Center protokolliert.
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
              {p.active ? <Pill color="green">Aktiv</Pill> : <Button size="sm" busy={busy === p.guid} onClick={() => activate(p.guid, p.name)}>Aktivieren</Button>}
            </div>
          </Card>
        ))}
      </div>
      <div className="flex flex-wrap gap-2">
        <Button icon={<Plus size={14} />} busy={busy === "high"} onClick={() => add("high")}>„Höchstleistung“ hinzufügen (falls ausgeblendet)</Button>
        <Button icon={<Plus size={14} />} busy={busy === "ultimate"} onClick={() => add("ultimate")}>„Ultimative Leistung“ hinzufügen</Button>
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
      const ok = await fb.confirm({ title: "Adminrechte erforderlich", body: `„${name}“ ist für alle Benutzer eingetragen. Windows fragt per UAC nach Bestätigung.`, confirmLabel: "Fortfahren" });
      if (!ok) return;
    }
    setBusy(id);
    const r = await fb.run(() => api.setStartup(id, enabled), `„${name}“ ${enabled ? "aktiviert" : "deaktiviert"}.`);
    if (r) set(r);
    setBusy(null);
  };
  const enabled = data?.filter((e) => e.enabled).length ?? 0;
  return (
    <div className="space-y-3">
      <InfoNote>Einträge werden wie im Task-Manager nur deaktiviert, nie gelöscht. Wirksam ab der nächsten Anmeldung. {data && `${enabled} von ${data.length} aktiv.`}</InfoNote>
      {error && <ErrorNote message={error} />}
      {loading && !data && <Spinner />}
      <div className="glass divide-y divide-(--color-line)">
        {data?.map((e) => (
          <div key={e.id} className="flex items-center gap-4 px-4 py-3">
            <div className="min-w-0 flex-1">
              <p className="font-medium">{e.name} {e.needsAdmin && <Pill color="amber">Admin</Pill>}</p>
              <p className="truncate text-xs text-(--color-faint)" title={e.command}>{e.sourceLabel} · {e.command}</p>
            </div>
            <Toggle checked={e.enabled} disabled={busy === e.id} onChange={(v) => toggle(e.id, e.name, v, e.needsAdmin)} label={e.name} />
          </div>
        ))}
        {data?.length === 0 && <Empty>Keine Autostart-Einträge gefunden.</Empty>}
      </div>
    </div>
  );
}
