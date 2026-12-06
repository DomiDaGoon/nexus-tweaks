import { t } from "../lib/i18n";
import { useEffect, useMemo, useState } from "react";
import { Activity, ArrowDown, FolderOpen, Pause, Play, Search, ShieldAlert, X } from "lucide-react";
import { api, type ProcessInfo } from "../lib/ipc";
import { bytes, duration } from "../lib/format";
import { Button, ErrorNote, PageHeader, Pill, Spinner, Toggle } from "../components/ui/primitives";
import { useFeedback } from "../components/ui/feedback";

type SortKey = "cpu" | "memoryBytes" | "name";

export function ProcessManager() {
  const fb = useFeedback();
  const [data, setData] = useState<ProcessInfo[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [live, setLive] = useState(true);
  const [q, setQ] = useState("");
  const [sort, setSort] = useState<SortKey>("cpu");
  const [hideSystem, setHideSystem] = useState(false);
  const [detail, setDetail] = useState<ProcessInfo | null>(null);

  const load = async () => {
    try {
      setData(await api.listProcesses());
      setError(null);
    } catch (e) {
      setError((e as Error).message);
    }
  };
  useEffect(() => {
    void load();
    if (!live) return;
    const timer = window.setInterval(() => document.visibilityState === "visible" && load(), 2500);
    return () => window.clearInterval(timer);
  }, [live]);

  const list = useMemo(() => {
    const s = q.trim().toLowerCase();
    return (data ?? [])
      .filter((p) => (!hideSystem || p.class === "normal") && (!s || p.name.toLowerCase().includes(s) || String(p.pid) === s || p.exe?.toLowerCase().includes(s)))
      .sort((a, b) => (sort === "name" ? a.name.localeCompare(b.name) : (b[sort] as number) - (a[sort] as number)));
  }, [data, q, sort, hideSystem]);

  const totals = useMemo(() => ({ count: data?.length ?? 0, cpu: (data ?? []).reduce((s, p) => s + p.cpu, 0) }), [data]);

  const kill = async (p: ProcessInfo) => {
    const ok = await fb.confirm({
      title: t("End “{n}”?", { n: p.name }),
      body: (
        <>
          PID {p.pid}{p.exe ? <> · <span className="font-mono text-xs break-all">{p.exe}</span></> : null}
          <br /><br />
          {p.class === "caution" ? <b className="text-amber-200">{t("This process belongs to Windows or a driver. Ending it can briefly disrupt the desktop, audio or graphics.")}</b> : t("Unsaved data in this program will be lost.")}
        </>
      ),
      confirmLabel: t("End"),
      danger: true,
    });
    if (!ok) return;
    await fb.run(() => api.killProcess(p.pid, p.name), t("“{n}” ended.", { n: p.name }));
    setDetail(null);
    await load();
  };

  const Th = ({ k, label, className = "" }: { k: SortKey; label: string; className?: string }) => (
    <th className={`cursor-pointer py-2 font-medium select-none hover:text-white ${className}`} onClick={() => setSort(k)}>
      {label} {sort === k && <ArrowDown size={11} className="inline" />}
    </th>
  );

  return (
    <div className="mx-auto max-w-7xl">
      <PageHeader title="Process Manager" subtitle={t("{n} processes · total CPU share {c} %", { n: totals.count, c: totals.cpu.toFixed(0) })} icon={<Activity size={20} />}
        action={<Button icon={live ? <Pause size={14} /> : <Play size={14} />} onClick={() => setLive((l) => !l)}>{live ? t("Pause") : "Live"}</Button>} />
      <div className="mb-3 flex flex-wrap items-center gap-3">
        <div className="relative min-w-60 flex-1">
          <Search size={15} className="absolute top-1/2 left-3 -translate-y-1/2 text-(--color-faint)" />
          <input value={q} onChange={(e) => setQ(e.target.value)} placeholder={t("Name, PID or path…")} className="h-9 w-full rounded-lg border border-(--color-line) bg-black/30 pr-3 pl-9 text-sm outline-none focus:border-violet-400/40" />
        </div>
        <label className="flex items-center gap-2 text-sm text-(--color-muted)"><Toggle checked={hideSystem} onChange={setHideSystem} label={t("Hide system processes")} /> {t("Apps only")}</label>
      </div>
      {error && <ErrorNote message={error} />}
      {!data && !error && <Spinner />}
      {data && (
        <div className="glass overflow-hidden">
          <div className="max-h-[calc(100vh-260px)] overflow-y-auto">
            <table className="w-full text-sm">
              <thead className="sticky top-0 bg-(--color-surface-2) text-left text-xs text-(--color-muted)">
                <tr><Th k="name" label={t("Process")} className="pl-4" /><th className="py-2 font-medium">PID</th><Th k="cpu" label="CPU" /><Th k="memoryBytes" label="RAM" /><th className="py-2 font-medium">{t("Type")}</th><th className="pr-4" /></tr>
              </thead>
              <tbody>
                {list.slice(0, 400).map((p) => (
                  <tr key={p.pid} className="cursor-pointer border-t border-(--color-line) hover:bg-white/[0.03]" onClick={() => setDetail(p)}>
                    <td className="max-w-80 truncate py-2 pl-4" title={p.exe ?? p.name}>{p.name}{p.overlay && <span className="ml-2"><Pill color="cyan">Overlay</Pill></span>}</td>
                    <td className="text-(--color-faint) tabular-nums">{p.pid}</td>
                    <td className={`tabular-nums ${p.cpu > 10 ? "text-amber-200" : ""}`}>{p.cpu.toFixed(1)} %</td>
                    <td className="tabular-nums">{bytes(p.memoryBytes)}</td>
                    <td>{p.class === "critical" ? <Pill color="red"><ShieldAlert size={10} /> {t("System-critical")}</Pill> : p.class === "caution" ? <Pill color="amber">System</Pill> : <Pill>App</Pill>}</td>
                    <td className="pr-4 text-right">
                      {p.class !== "critical" && <button onClick={(e) => { e.stopPropagation(); void kill(p); }} className="rounded p-1 text-(--color-faint) hover:bg-red-500/10 hover:text-red-300" title={t("End")}><X size={14} /></button>}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
      {detail && (
        <div className="glass fixed right-6 bottom-6 z-30 w-96 p-5 shadow-2xl">
          <div className="mb-3 flex items-start justify-between"><h3 className="font-bold break-all">{detail.name}</h3><button onClick={() => setDetail(null)} className="text-(--color-faint) hover:text-white"><X size={16} /></button></div>
          <dl className="space-y-1 text-sm">
            <div className="flex justify-between"><dt className="text-(--color-muted)">{t("PID / parent")}</dt><dd>{detail.pid} / {detail.parentPid ?? "–"}</dd></div>
            <div className="flex justify-between"><dt className="text-(--color-muted)">CPU</dt><dd>{detail.cpu.toFixed(1)} %</dd></div>
            <div className="flex justify-between"><dt className="text-(--color-muted)">RAM</dt><dd>{bytes(detail.memoryBytes)}</dd></div>
            <div className="flex justify-between"><dt className="text-(--color-muted)">{t("Uptime")}</dt><dd>{duration(detail.runTimeSecs)}</dd></div>
            {detail.overlay && <div className="text-cyan-200">{t(detail.overlay)}</div>}
            <div className="pt-1 font-mono text-xs break-all text-(--color-faint)">{detail.exe ?? t("Path not available (missing rights)")}</div>
          </dl>
          <div className="mt-4 flex gap-2">
            {detail.exe && <Button size="sm" icon={<FolderOpen size={12} />} onClick={() => api.revealPath(detail.exe!)}>{t("File location")}</Button>}
            {detail.class !== "critical" ? <Button size="sm" variant="danger" onClick={() => kill(detail)}>{t("End")}</Button> : <span className="text-xs text-red-300">{t("Protected – can’t be ended.")}</span>}
          </div>
        </div>
      )}
    </div>
  );
}
