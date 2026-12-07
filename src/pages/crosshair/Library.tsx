import { t } from "../../lib/i18n";
import { useMemo, useRef, useState } from "react";
import { Copy, Crosshair, Download, FileText, LayoutGrid, List, Pencil, Plus, Search, Star, Trash2, Upload } from "lucide-react";
import { api } from "../../lib/ipc";
import { cleanDesign, newId, presets, type Design } from "../../lib/crosshair/model";
import { renderPngBase64, renderSvg, svgDataUrl, utf8Base64 } from "../../lib/crosshair/render";
import type { Lab } from "../../lib/crosshair/useLab";
import { useFeedback } from "../../components/ui/feedback";
import { Button, Card, Empty, Pill } from "../../components/ui/primitives";

const INPUT = "h-9 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none focus:border-violet-400/40";
const SELECT = "h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white";

export function Thumb({ d, className = "" }: { d: Design; className?: string }) {
  const src = useMemo(() => svgDataUrl(renderSvg(d, { uid: `t${d.id}` })), [d]);
  return (
    <div className={`grid place-items-center overflow-hidden rounded-xl border border-(--color-line) bg-[#0b0b12] ${className}`}>
      <img src={src} alt="" className="h-full w-full object-contain" style={{ transform: "scale(2.2)" }} draggable={false} />
    </div>
  );
}

export async function exportDesign(d: Design, ext: "json" | "png" | "svg") {
  const data = ext === "json" ? utf8Base64(JSON.stringify(d, null, 2)) : ext === "svg" ? utf8Base64(renderSvg(d, { uid: "export", px: 512 })) : await renderPngBase64(d, 512);
  return api.crosshairExport(d.name, ext, data);
}

export function Library({ lab, onOpen }: { lab: Lab; onOpen: (id: string) => void }) {
  const fb = useFeedback();
  const [q, setQ] = useState("");
  const [sort, setSort] = useState<"updated" | "created" | "name">("updated");
  const [favOnly, setFavOnly] = useState(false);
  const [listView, setListView] = useState(false);
  const [renaming, setRenaming] = useState<string | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const designs = lab.lib?.designs ?? [];

  const shown = useMemo(() => {
    const s = q.trim().toLowerCase();
    return designs
      .filter((d) => (!favOnly || d.favorite) && (!s || d.name.toLowerCase().includes(s)))
      .sort((a, b) => (sort === "name" ? a.name.localeCompare(b.name) : sort === "created" ? b.createdMs - a.createdMs : b.updatedMs - a.updatedMs));
  }, [designs, q, sort, favOnly]);

  const doExport = async (d: Design, ext: "json" | "png" | "svg") => {
    const r = await fb.run(() => exportDesign(d, ext));
    if (r) fb.toast("success", t("Saved to {p}", { p: r }));
  };

  const doImport = async (file: File) => {
    if (file.size > 30 * 1024 * 1024) return fb.toast("error", t("File too large"));
    let parsed: { design: Design; dropped: number };
    try {
      parsed = cleanDesign(JSON.parse(await file.text()));
    } catch (e) {
      return fb.toast("error", e instanceof SyntaxError ? t("This file is not a WRATH crosshair.") : t((e as Error).message));
    }
    const { design, dropped } = parsed;
    const ok = await fb.confirm({
      title: t("Import “{n}”?", { n: design.name }),
      body: (
        <div className="flex items-center gap-4">
          <Thumb d={design} className="h-24 w-24 shrink-0" />
          <div className="space-y-1">
            <p>{t("{n} layers", { n: design.layers.length })}</p>
            {dropped > 0 && <p className="text-amber-200">{t("{n} unsupported elements were skipped.", { n: dropped })}</p>}
          </div>
        </div>
      ),
      confirmLabel: t("Import"),
    });
    if (!ok) return;
    const exists = designs.some((d) => d.id === design.id);
    let final = design;
    if (exists) {
      const overwrite = await fb.confirm({ title: t("Overwrite existing crosshair?"), body: t("A crosshair with the same ID already exists. Overwrite it, or cancel to keep both."), confirmLabel: t("Overwrite"), danger: true });
      if (!overwrite) final = { ...design, id: newId(), name: `${design.name} (2)` };
    }
    lab.upsert(final);
    fb.toast("success", t("Crosshair imported."));
  };

  return (
    <div className="space-y-4">
      <Card>
        <div className="flex flex-wrap items-center gap-2">
          <div className="relative min-w-48 flex-1">
            <Search size={14} className="absolute top-2.5 left-3 text-(--color-faint)" />
            <input value={q} onChange={(e) => setQ(e.target.value)} placeholder={t("Search")} className={`${INPUT} w-full pl-8`} />
          </div>
          <select value={sort} onChange={(e) => setSort(e.target.value as typeof sort)} className={SELECT} aria-label={t("Sort")}>
            <option value="updated">{t("Last changed")}</option>
            <option value="created">{t("Newest")}</option>
            <option value="name">{t("Name")}</option>
          </select>
          <Button icon={<Star size={14} className={favOnly ? "fill-amber-300 text-amber-300" : ""} />} variant={favOnly ? "subtle" : "ghost"} onClick={() => setFavOnly((f) => !f)}>{t("Favorites")}</Button>
          <Button icon={listView ? <LayoutGrid size={14} /> : <List size={14} />} onClick={() => setListView((v) => !v)} title={listView ? t("Grid view") : t("List view")} />
          <Button icon={<Upload size={14} />} onClick={() => fileRef.current?.click()}>{t("Import")}</Button>
          <input ref={fileRef} type="file" accept=".json,application/json" className="hidden" onChange={(e) => {
            const f = e.target.files?.[0];
            if (f) void doImport(f);
            e.target.value = "";
          }} />
          <select value="" onChange={(e) => {
            const v = e.target.value;
            if (!v) return;
            const p = presets().find((x) => x.name === v);
            const d = v === "__blank" ? lab.create(t("New crosshair"), { ...presets()[0]!, layers: [] }) : lab.create(t(v), p);
            onOpen(d.id);
          }} className={SELECT} aria-label={t("New crosshair")}>
            <option value="">+ {t("New crosshair")}</option>
            <option value="__blank">{t("Blank")}</option>
            {presets().map((p) => <option key={p.name} value={p.name}>{t(p.name)}</option>)}
          </select>
        </div>
      </Card>

      {!shown.length && <Empty>{designs.length ? t("No crosshair matches your search.") : t("No crosshairs yet – create your first one.")}</Empty>}

      <div className={listView ? "space-y-2" : "grid gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4"}>
        {shown.map((d) => {
          const active = lab.overlay?.designId === d.id;
          const actions = (
            <div className="flex flex-wrap gap-1.5">
              <Button size="sm" variant="primary" icon={<Pencil size={12} />} onClick={() => onOpen(d.id)}>{t("Edit")}</Button>
              <Button size="sm" icon={<Crosshair size={12} />} variant={active ? "subtle" : "ghost"} onClick={() => void fb.run(() => lab.useAsOverlay(d), t("Crosshair is now shown as overlay."))}>{active ? t("Overlay") : t("Use")}</Button>
              <Button size="sm" icon={<Copy size={12} />} onClick={() => lab.create(`${d.name} ${t("copy")}`, d)} title={t("Duplicate")} />
              <Button size="sm" icon={<FileText size={12} />} onClick={() => void doExport(d, "json")} title={t("Export JSON")} />
              <Button size="sm" icon={<Download size={12} />} onClick={() => void doExport(d, "png")} title={t("Export PNG")}>PNG</Button>
              <Button size="sm" onClick={() => void doExport(d, "svg")} title={t("Export SVG")}>SVG</Button>
              <Button size="sm" variant="danger" icon={<Trash2 size={12} />} title={t("Delete")} onClick={async () => {
                if (await fb.confirm({ title: t("Delete “{n}”?", { n: d.name }), body: t("This can’t be undone. Export it first if you want to keep a copy."), confirmLabel: t("Delete"), danger: true })) lab.remove(d.id);
              }} />
            </div>
          );
          const title = renaming === d.id ? (
            <input autoFocus defaultValue={d.name} maxLength={40} className="h-7 w-full rounded bg-black/40 px-2 text-sm outline-none"
              onBlur={(e) => { lab.upsert({ ...d, name: e.target.value.trim() || d.name }); setRenaming(null); }}
              onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} />
          ) : (
            <button onDoubleClick={() => setRenaming(d.id)} title={t("Double-click to rename")} className="min-w-0 truncate text-left font-semibold">{t(d.name)}</button>
          );
          const star = (
            <button aria-label={t("Favorite")} onClick={() => lab.upsert({ ...d, favorite: !d.favorite })} className="text-(--color-muted) hover:text-amber-300">
              <Star size={15} className={d.favorite ? "fill-amber-300 text-amber-300" : ""} />
            </button>
          );
          return listView ? (
            <Card key={d.id}>
              <div className="flex flex-wrap items-center gap-4">
                <Thumb d={d} className="h-14 w-14 shrink-0" />
                <div className="min-w-40 flex-1">
                  <div className="flex items-center gap-2">{title}{star}{active && <Pill color="green">{t("Overlay")}</Pill>}</div>
                  <p className="text-xs text-(--color-faint)">{t("Changed {d}", { d: new Date(d.updatedMs).toLocaleString() })}</p>
                </div>
                {actions}
              </div>
            </Card>
          ) : (
            <Card key={d.id}>
              <Thumb d={d} className="aspect-square w-full cursor-pointer" />
              <div className="mt-3 flex items-center justify-between gap-2">{title}{star}</div>
              <p className="mt-0.5 mb-3 flex items-center gap-2 text-xs text-(--color-faint)">
                {t("Changed {d}", { d: new Date(d.updatedMs).toLocaleDateString() })}
                {active && <Pill color="green">{t("Overlay")}</Pill>}
              </p>
              {actions}
            </Card>
          );
        })}
      </div>
      <p className="text-xs text-(--color-faint)">
        <Plus size={11} className="mr-1 inline" />
        {t("Designs are saved automatically on this PC. JSON exports keep every layer and can be imported again.")}
      </p>
    </div>
  );
}
