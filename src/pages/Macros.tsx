import { t } from "../lib/i18n";
import { useEffect, useMemo, useState } from "react";
import { Keyboard, Plus, Save, Trash2, Undo2, X } from "lucide-react";
import { api, type MacroConfig, type MacroDef } from "../lib/ipc";
import { vkFromEvent, vkLabel } from "../lib/keys";
import { useLoad } from "../hooks/useLoad";
import { useFeedback } from "../components/ui/feedback";
import { Button, Card, Empty, ErrorNote, InfoNote, PageHeader, Pill, Spinner, Toggle } from "../components/ui/primitives";

const MAX_MACROS = 32;
const MAX_ACTIONS = 8;
const INPUT = "h-9 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none focus:border-violet-400/40";
const SELECT = "h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white";

const newId = () => Math.random().toString(36).slice(2, 10);

/** Spam interval per extra key in ms (older macros only stored one speed for all keys). */
const msOf = (m: MacroDef) => m.actions.map((_, i) => m.intervals?.[i] ?? Math.round(1000 / Math.max(1, m.rate)));

/** Button that waits for the next key press. */
function KeyCapture({ value, onChange, placeholder }: { value: number | null; onChange: (vk: number) => void; placeholder: string }) {
  const [listening, setListening] = useState(false);
  useEffect(() => {
    if (!listening) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const vk = vkFromEvent(e);
      if (vk != null) onChange(vk);
      setListening(false);
    };
    const cancel = () => setListening(false);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("blur", cancel);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("blur", cancel);
    };
  }, [listening, onChange]);
  return (
    <button
      onClick={() => setListening((l) => !l)}
      className={`h-9 min-w-24 rounded-lg border px-3 font-mono text-sm font-semibold transition-colors ${
        listening ? "animate-pulse border-violet-400/60 bg-violet-500/20 text-violet-100" : "border-(--color-line-strong) bg-white/[0.04] text-white hover:bg-white/[0.08]"
      }`}
    >
      {listening ? t("Press a key…") : value != null ? vkLabel(value) : placeholder}
    </button>
  );
}

function MacroCard({ m, games, onChange, onDelete }: {
  m: MacroDef; games: Array<{ name: string; exe: string }>; onChange: (m: MacroDef) => void; onDelete: () => void;
}) {
  const set = (patch: Partial<MacroDef>) => onChange({ ...m, ...patch });
  const appKnown = m.app == null || games.some((g) => g.exe === m.app);
  const [customApp, setCustomApp] = useState(!appKnown);

  return (
    <Card>
      <div className="flex flex-wrap items-center gap-3">
        <Toggle checked={m.enabled} onChange={(v) => set({ enabled: v })} label={t("Enabled")} />
        <input value={m.name} onChange={(e) => set({ name: e.target.value })} placeholder={t("Macro name")} maxLength={40} className={`${INPUT} min-w-0 flex-1`} />
        <Button size="sm" variant="danger" icon={<Trash2 size={13} />} onClick={onDelete}>{t("Delete")}</Button>
      </div>

      <div className="mt-4 flex flex-wrap items-center gap-2 text-sm">
        <span className="text-(--color-muted)">{t("When I press")}</span>
        <KeyCapture value={m.trigger || null} onChange={(vk) => set({ trigger: vk })} placeholder={t("Choose key")} />
        <span className="text-(--color-muted)">{m.mode === "repeat" ? t("hold to spam") : m.blockTrigger ? t("press instead") : t("also press")}</span>
        {m.actions.map((vk, i) => (
          <span key={i} className="inline-flex h-9 items-center gap-1 rounded-lg border border-cyan-400/30 bg-cyan-400/10 pr-1 pl-3 font-mono font-semibold text-cyan-100">
            {vkLabel(vk)}
            <button aria-label={t("Remove")} onClick={() => set({ actions: m.actions.filter((_, j) => j !== i), intervals: msOf(m).filter((_, j) => j !== i) })} className="rounded p-1 hover:bg-white/10">
              <X size={12} />
            </button>
          </span>
        ))}
        {m.actions.length < MAX_ACTIONS && (
          <KeyCapture value={null} onChange={(vk) => !m.actions.includes(vk) && (vk !== m.trigger || m.mode === "repeat") && set({ actions: [...m.actions, vk], intervals: [...msOf(m), msOf(m)[0] ?? 100] })} placeholder={m.actions.length ? "+" : t("Add key")} />
        )}
      </div>

      <div className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <label className="text-xs text-(--color-muted)">
          {t("Mode")}
          <select value={m.mode} onChange={(e) => {
            const mode = e.target.value as MacroDef["mode"];
            // Leaving spam mode: the trigger can't be one of its own extra keys any more.
            set({ mode, actions: mode === "repeat" ? m.actions : m.actions.filter((a) => a !== m.trigger) });
          }} className={`${SELECT} mt-1 block w-full`}>
            <option value="hold">{t("Hold together")}</option>
            <option value="tap">{t("Tap once")}</option>
            <option value="repeat">{t("Spam while held")}</option>
          </select>
        </label>
        <label className="text-xs text-(--color-muted)">
          {t("Delay (ms)")}
          <input type="number" min={0} max={2000} step={5} value={m.delayMs} onChange={(e) => set({ delayMs: Math.max(0, Math.min(2000, Math.round(Number(e.target.value) || 0))) })} className={`${INPUT} mt-1 block w-full`} />
        </label>
        <label className="text-xs text-(--color-muted)">
          {t("Active in")}
          <select
            value={customApp ? "__custom" : m.app ?? ""}
            onChange={(e) => {
              const v = e.target.value;
              if (v === "__custom") setCustomApp(true);
              else {
                setCustomApp(false);
                set({ app: v || null });
              }
            }}
            className={`${SELECT} mt-1 block w-full`}
          >
            <option value="">{t("All programs")}</option>
            {games.map((g) => <option key={g.exe} value={g.exe}>{g.name}</option>)}
            <option value="__custom">{t("Other program…")}</option>
          </select>
          {customApp && (
            <input value={m.app ?? ""} onChange={(e) => set({ app: e.target.value || null })} placeholder="game.exe" className={`${INPUT} mt-2 block w-full`} />
          )}
        </label>
        <div className="text-xs text-(--color-muted)">
          {t("Block original key")}
          <div className="mt-2 flex items-center gap-2">
            <Toggle checked={m.blockTrigger} onChange={(v) => set({ blockTrigger: v })} label={t("Block original key")} />
            <span>{m.blockTrigger ? t("Only the new keys") : t("Original key too")}</span>
          </div>
        </div>
      </div>
      {m.mode === "repeat" && m.actions.length > 0 && (
        <div className="mt-4 rounded-xl border border-(--color-line) bg-white/[0.02] p-3">
          <p className="mb-2 text-xs font-semibold text-(--color-muted)">{t("Speed per key")}</p>
          <div className="space-y-2">
            {m.actions.map((vk, i) => {
              const ms = msOf(m)[i]!;
              return (
                <div key={i} className="flex flex-wrap items-center gap-3 text-sm">
                  <span className="inline-flex h-8 min-w-14 items-center justify-center rounded-lg border border-cyan-400/30 bg-cyan-400/10 px-2 font-mono font-semibold text-cyan-100">{vkLabel(vk)}</span>
                  <span className="text-(--color-muted)">{t("every")}</span>
                  <input type="number" min={1} max={1000} step={1} value={ms}
                    onChange={(e) => set({ intervals: msOf(m).map((x, j) => (j === i ? Math.max(1, Math.min(1000, Math.round(Number(e.target.value) || 1))) : x)) })}
                    className={`${INPUT} w-24 text-right font-mono`} aria-label={t("Interval in ms")} />
                  <span className="text-(--color-muted)">ms</span>
                  <span className="text-xs text-(--color-faint)">= {t("{n} per second", { n: Math.round(1000 / ms) })}</span>
                </div>
              );
            })}
          </div>
          <div className="mt-3 flex flex-wrap items-center gap-1.5 text-xs text-(--color-muted)">
            {t("All keys:")}
            {[1, 5, 10, 16, 33, 50, 100].map((ms) => (
              <button key={ms} onClick={() => set({ intervals: m.actions.map(() => ms) })}
                className="rounded-md border border-(--color-line) px-2 py-0.5 hover:text-white">{ms} ms</button>
            ))}
          </div>
          {msOf(m).some((x) => x < 16) && (
            <p className="mt-3 text-xs text-amber-200/90">{t("Under ~16 ms most games can’t tell the presses apart – they read input once per frame (60 FPS ≈ 16 ms, 240 FPS ≈ 4 ms). Very short intervals also cost more CPU.")}</p>
          )}
        </div>
      )}
      <p className="mt-3 text-xs text-(--color-muted)">
        {m.mode === "hold"
          ? t("The extra keys stay pressed as long as you hold the trigger key.")
          : m.mode === "tap"
            ? t("The extra keys are pressed and released once, one after another.")
            : m.actions.includes(m.trigger)
              ? t("While you hold the key, it is pressed again and again at the chosen speed – the game only sees the spammed presses.")
              : t("While you hold the trigger key, the extra keys are pressed again and again at the chosen speed.")}
      </p>
    </Card>
  );
}

export function Macros() {
  const fb = useFeedback();
  const loaded = useLoad(() => api.macrosGet());
  const gamesLoad = useLoad(() => api.listGames());
  const [draft, setDraft] = useState<MacroConfig | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (loaded.data && !draft) setDraft(loaded.data);
  }, [loaded.data, draft]);

  const games = useMemo(
    () => (gamesLoad.data ?? []).filter((g) => g.installed && g.processNames[0]).map((g) => ({ name: g.name, exe: g.processNames[0]!.toLowerCase() })),
    [gamesLoad.data],
  );

  const dirty = !!draft && !!loaded.data && JSON.stringify({ ...draft, running: 0 }) !== JSON.stringify({ ...loaded.data, running: 0 });

  const save = async (next: MacroConfig) => {
    for (const m of next.macros) {
      if (m.enabled && (!m.trigger || !m.actions.length)) {
        fb.toast("error", t("Every active macro needs a trigger key and at least one key to press."));
        return;
      }
    }
    setSaving(true);
    const r = await fb.run(() => api.macrosSave({ enabled: next.enabled, macros: next.macros.map((m) => ({ ...m, intervals: m.mode === "repeat" ? msOf(m) : [] })) }), (c) => (c.enabled ? t("Macros saved and active.") : t("Macros saved – switched off.")));
    setSaving(false);
    if (r) {
      setDraft(r);
      loaded.reload();
    }
  };

  const update = (id: string, m: MacroDef) => setDraft((d) => d && { ...d, macros: d.macros.map((x) => (x.id === id ? m : x)) });
  const add = () =>
    setDraft((d) => d && {
      ...d,
      macros: [...d.macros, { id: newId(), name: t("Macro {n}", { n: d.macros.length + 1 }), trigger: 0, actions: [], mode: "hold", delayMs: 0, blockTrigger: false, app: null, enabled: true, rate: 10, intervals: [] }],
    });

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      <PageHeader
        title={t("Macros")}
        subtitle={t("Press extra keys automatically when you press a key – e.g. F also presses G.")}
        icon={<Keyboard size={20} />}
        action={draft && (
          <div className="flex items-center gap-3">
            {draft.running ? <Pill color="green">{t("Running")}</Pill> : <Pill>{t("Off")}</Pill>}
            <Toggle checked={draft.enabled} disabled={saving} onChange={(v) => void save({ ...draft, enabled: v })} label={t("Macros on")} />
          </div>
        )}
      />

      <InfoNote tone="warn">
        {t("Macros are against the rules in many competitive games and tournaments (e.g. Fortnite tournaments, Valorant) and some anti-cheats block simulated keys. Use them at your own risk – WRATH doesn’t touch game files or anti-cheat, it only simulates key presses.")}
      </InfoNote>

      {loaded.error && <ErrorNote message={loaded.error} />}
      {!draft && !loaded.error && <Spinner />}

      {draft && (
        <>
          {draft.macros.length === 0 && <Empty>{t("No macros yet. Add one to get started.")}</Empty>}
          {draft.macros.map((m) => (
            <MacroCard
              key={m.id}
              m={m}
              games={games}
              onChange={(n) => update(m.id, n)}
              onDelete={() => setDraft((d) => d && { ...d, macros: d.macros.filter((x) => x.id !== m.id) })}
            />
          ))}
          <div className="flex flex-wrap items-center gap-3">
            <Button icon={<Plus size={14} />} onClick={add} disabled={draft.macros.length >= MAX_MACROS}>{t("Add macro")}</Button>
            <div className="ml-auto flex gap-3">
              {dirty && <Button icon={<Undo2 size={14} />} onClick={() => loaded.data && setDraft(loaded.data)}>{t("Discard")}</Button>}
              <Button variant="primary" icon={<Save size={14} />} busy={saving} disabled={!dirty} onClick={() => void save(draft)}>{t("Save")}</Button>
            </div>
          </div>
          <p className="text-xs text-(--color-muted)">
            {t("Changes only take effect after saving. Macros keep running in the background while WRATH is open (also minimized) and start again with the app.")}
          </p>
        </>
      )}
    </div>
  );
}
