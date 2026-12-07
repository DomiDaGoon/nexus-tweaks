import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { CrosshairOverlayView } from "./components/CrosshairOverlayView";
import "./styles.css";

/** The crosshair overlay window loads the same bundle but only renders the crosshair. */
function isOverlayWindow() {
  try {
    const meta = (window as unknown as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } }).__TAURI_INTERNALS__;
    return meta?.metadata?.currentWindow?.label === "overlay";
  } catch {
    return false;
  }
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>{isOverlayWindow() ? <CrosshairOverlayView /> : <App />}</StrictMode>,
);
