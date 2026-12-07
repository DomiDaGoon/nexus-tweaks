import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../lib/ipc";

/** Content of the transparent overlay window: only the crosshair SVG, nothing else. */
export function CrosshairOverlayView() {
  const [svg, setSvg] = useState("");
  useEffect(() => {
    for (const el of [document.documentElement, document.body, document.getElementById("root")]) {
      if (el) el.style.background = "transparent";
    }
    api.overlaySvg().then(setSvg).catch(() => {});
    let un: (() => void) | undefined;
    listen<string>("wrath://overlay-svg", (e) => setSvg(e.payload)).then((u) => (un = u));
    return () => un?.();
  }, []);
  // The SVG comes from WRATH's own renderer (text is escaped, images are validated data URLs).
  return <div className="crosshair-overlay pointer-events-none h-full w-full" dangerouslySetInnerHTML={{ __html: svg }} />;
}
