import { t } from "../lib/i18n";
import { useCallback, useState } from "react";
import { Crosshair, Pencil, Plus, Star } from "lucide-react";
import { useLab } from "../lib/crosshair/useLab";
import type { Design } from "../lib/crosshair/model";
import { useFeedback } from "../components/ui/feedback";
import { Button, Card, Empty, ErrorNote, PageHeader, Pill, Spinner, Tabs, Toggle } from "../components/ui/primitives";
import { Designer } from "./crosshair/Designer";
import { Library, Thumb } from "./crosshair/Library";
import { OverlayPanel, hotkeyLabel } from "./crosshair/OverlayPanel";

type Tab = "overview" | "designer" | "library" | "overlay";

export function CrosshairLab() {
  const fb = useFeedback();
  const lab = useLab();
  const [tab, setTab] = useState<Tab>("overview");
  const [editing, setEditing] = useState<string | null>(null);

  const designs = lab.lib?.designs ?? [];
  const editDesign = designs.find((d) => d.id === editing) ?? designs.find((d) => d.id === lab.lib?.recent[0]) ?? designs[0] ?? null;
  const overlayDesign = designs.find((d) => d.id === lab.overlay?.designId) ?? null;

  const open = useCallback((id: string) => {
    setEditing(id);
    lab.touch(id);
    setTab("designer");
  }, [lab]);

  const newOne = () => open(lab.create(t("New crosshair")).id);

  const card = (d: Design) => (
    <button key={d.id} onClick={() => open(d.id)} className="group text-left">
      <Thumb d={d} className="aspect-square w-full transition-colors group-hover:border-violet-400/40" />
      <p className="mt-1.5 truncate text-xs text-(--color-muted) group-hover:text-white">{t(d.name)}</p>
    </button>
  );

  return (
    <div className="mx-auto max-w-[1500px] space-y-4">
      <PageHeader
        title="Crosshair Lab"
        subtitle={t("Design your own crosshair and show it as an overlay on top of any game.")}
        icon={<Crosshair size={20} />}
        action={lab.overlay && (
          <div className="flex items-center gap-3">
            <span className="hidden text-xs text-(--color-faint) md:inline">{hotkeyLabel(lab.overlay.hotkey)}</span>
            {lab.overlay.visible ? <Pill color="green">{t("Overlay on")}</Pill> : <Pill>{t("Overlay off")}</Pill>}
            <Toggle checked={lab.overlay.visible} disabled={!lab.overlay.svg} onChange={(v) => void fb.run(() => lab.updateOverlay({ visible: v }) as Promise<unknown>)} label={t("Show overlay")} />
          </div>
        )}
      />
      <Tabs<Tab>
        tabs={[
          { id: "overview", label: t("Overview") },
          { id: "designer", label: t("Designer") },
          { id: "library", label: t("My Crosshairs"), count: designs.length },
          { id: "overlay", label: t("Overlay") },
        ]}
        active={tab}
        onChange={setTab}
      />
      {lab.error && <ErrorNote message={t(lab.error)} />}
      {!lab.lib && !lab.error && <Spinner />}

      {lab.lib && tab === "overview" && (
        <div className="grid gap-4 lg:grid-cols-3">
          <Card title={t("Current overlay")} className="lg:row-span-2">
            {overlayDesign ? (
              <>
                <Thumb d={overlayDesign} className="aspect-square w-full" />
                <p className="mt-3 font-semibold">{t(overlayDesign.name)}</p>
              </>
            ) : (
              <Empty>{t("No overlay crosshair chosen yet.")}</Empty>
            )}
            <div className="mt-4 flex flex-wrap gap-2">
              {overlayDesign && <Button size="sm" icon={<Pencil size={12} />} onClick={() => open(overlayDesign.id)}>{t("Edit")}</Button>}
              <Button size="sm" onClick={() => setTab("overlay")}>{t("Overlay settings")}</Button>
            </div>
          </Card>
          <Card title={t("Quick start")}>
            <div className="grid grid-cols-3 gap-3 text-center">
              <div><p className="text-3xl font-bold">{designs.length}</p><p className="text-xs text-(--color-muted)">{t("Saved designs")}</p></div>
              <div><p className="text-3xl font-bold">{designs.filter((d) => d.favorite).length}</p><p className="text-xs text-(--color-muted)">{t("Favorites")}</p></div>
              <div><p className="text-3xl font-bold">{lab.overlay?.visible ? t("On") : t("Off")}</p><p className="text-xs text-(--color-muted)">{t("Overlay")}</p></div>
            </div>
            <div className="mt-5 flex flex-wrap gap-2">
              <Button variant="primary" icon={<Plus size={14} />} onClick={newOne}>{t("New crosshair")}</Button>
              <Button icon={<Pencil size={14} />} onClick={() => setTab("designer")}>{t("Open designer")}</Button>
              <Button onClick={() => setTab("library")}>{t("My Crosshairs")}</Button>
            </div>
          </Card>
          <Card title={t("Recently edited")}>
            {lab.lib.recent.length ? (
              <div className="grid grid-cols-4 gap-3">{lab.lib.recent.slice(0, 4).map((id) => designs.find((d) => d.id === id)).filter((d): d is Design => !!d).map(card)}</div>
            ) : <p className="text-sm text-(--color-muted)">{t("Nothing yet – open a crosshair in the designer.")}</p>}
          </Card>
          <Card title={t("Favorites")} icon={<Star size={14} />} className="lg:col-span-2">
            {designs.some((d) => d.favorite) ? (
              <div className="grid grid-cols-4 gap-3 sm:grid-cols-6">{designs.filter((d) => d.favorite).slice(0, 12).map(card)}</div>
            ) : <p className="text-sm text-(--color-muted)">{t("Mark crosshairs with the star in My Crosshairs to see them here.")}</p>}
          </Card>
        </div>
      )}

      {lab.lib && tab === "designer" && (editDesign ? (
        <>
          <div className="flex flex-wrap items-center gap-3">
            <select value={editDesign.id} onChange={(e) => open(e.target.value)} className="h-9 rounded-lg border border-(--color-line) bg-(--color-surface-2) px-3 text-sm text-white" aria-label={t("Crosshair")}>
              {designs.map((d) => <option key={d.id} value={d.id}>{t(d.name)}</option>)}
            </select>
            <input value={editDesign.name} maxLength={40} onChange={(e) => lab.upsert({ ...editDesign, name: e.target.value })}
              className="h-9 w-56 rounded-lg border border-(--color-line) bg-black/30 px-3 text-sm outline-none focus:border-violet-400/40" aria-label={t("Name")} />
            <span className="text-xs text-(--color-faint)">{t("Saved automatically")}</span>
            <Button size="sm" icon={<Plus size={12} />} onClick={newOne} className="ml-auto">{t("New crosshair")}</Button>
          </div>
          <Designer
            design={editDesign}
            onChange={lab.upsert}
            isOverlay={lab.overlay?.designId === editDesign.id}
            onUseOverlay={() => void fb.run(() => lab.useAsOverlay(editDesign) as Promise<unknown>, t("Crosshair is now shown as overlay."))}
          />
        </>
      ) : (
        <Empty>{t("No crosshairs yet – create your first one.")}</Empty>
      ))}

      {lab.lib && tab === "library" && <Library lab={lab} onOpen={open} />}
      {lab.lib && tab === "overlay" && <OverlayPanel lab={lab} />}
    </div>
  );
}
