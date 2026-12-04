# WRATH TWEAKS

PC-, Windows-, Netzwerk- und Gaming-Optimierung für Windows 10/11 – Tauri 2 · Rust · React · TypeScript.

Jede Systemänderung wird **vorher gesichert, danach geprüft und ist einzeln rückgängig machbar**.
Keine Telemetrie, keine Downloads, keine Änderungen an Defender, Firewall, Anti-Cheat oder Spieldateien.

---

## So bekommst du die App (Windows)

### Weg A – fertiger Installer von GitHub
Unter **github.com/DomiDaGoon/nexus-tweaks/releases** die neueste `…_x64-setup.exe` herunterladen und ausführen.
Ab Version 1.1.0 aktualisiert sich die App danach selbst (Hinweis oben in der App bzw. *Settings → Nach Updates suchen*).

**Neue Version veröffentlichen:** Version in `package.json`, `src-tauri/Cargo.toml` und `src-tauri/tauri.conf.json` erhöhen, Eintrag in `CHANGELOG.md`, Tag `vX.Y.Z` pushen. GitHub Actions baut, signiert (Secret `TAURI_SIGNING_PRIVATE_KEY`) und veröffentlicht das Release samt `latest.json`.

### Weg B – lokal bauen
1. ZIP entpacken (z. B. nach `C:\Projekte\nexus-tweaks` – **kein** OneDrive-Ordner).
2. `SETUP-TOOLS.bat` doppelklicken (installiert Node.js, Rust, C++ Build Tools über winget). Danach Fenster schließen.
3. `BUILD.bat` doppelklicken. Beim ersten Mal 10–20 Minuten.
4. Der Installer öffnet sich: `src-tauri\target\release\bundle\nsis\WRATH TWEAKS_<version>_x64-setup.exe`.

Zum Ausprobieren ohne Installer: `START-DEV.bat`.

> Windows SmartScreen warnt bei unsignierten Installern („Unbekannter Herausgeber“). Das ist bei selbst gebauten Apps normal: „Weitere Informationen → Trotzdem ausführen“.

---

## Funktionen

| Modul | Was funktioniert |
|---|---|
| **Dashboard** | CPU/RAM/Netz live, GPU live (NVIDIA), Latenz/Jitter/Verlust, Laufwerke, **OPTIMIZE MY PC** (Analyse → Empfehlungen mit Begründung → Auswahl → Anwenden) |
| **Quick Optimize** | Profile Gaming Mode, Maximum Performance, Low Latency, Balanced, Default Windows, Custom · **APPLY GAMING MODE** mit Zurücksetzen beim Beenden |
| **Windows Tweaks** | 26 geprüfte Tweaks (Status, Erklärung, Wirkung, Nachteile, Apply, Undo, Favoriten, Suche, Filter) · Energieschemata inkl. Höchstleistung/Ultimativ · Autostart-Manager |
| **Gaming Optimization** | Live-Limit-Analyse (CPU-/GPU-/RAM-/VRAM-Limit), Overlay-Erkennung, Windows-Gaming-Status, Frame-Limit/V-Sync/Reflex erklärt |
| **Game Profiles** | Erkennung der 12 Startspiele (Steam, Epic, Riot, Standardpfade) + eigene Spiele · Config-Backup/-Restore · GPU-Präferenz pro Spiel · Profil pro Spiel · **automatische Aktivierung beim Spielstart** |
| **CPU & GPU** | Hardware, Treiberversion/-datum, Kernlast, GPU-Takt/Temp/VRAM (NVIDIA), offizielle Treiberlinks, Reflex/Anti-Lag-Infos |
| **Input Delay** | Maus-/Tastatur-/USB-/PCIe-Status, VRR, HAGS, DPC-Hinweise |
| **Network** | Adapter, Latenz/Jitter/Verlust gegen beliebige Hosts, DNS-Benchmark direkt am Server, DNS-Profile (Cloudflare/Google/Quad9/Custom/Automatisch) mit Backup, DNS-Cache leeren |
| **Process Manager** | Live-Liste, Suche, Sortierung, Details, Beenden mit Bestätigung, Schutz systemkritischer Prozesse |
| **Benchmark** | Systemlast-, CPU- und Speichertest · Ø/Min/Max/σ · Vorher/Nachher mit Rauschbewertung |
| **Cleaner** | Temp, Shader-Caches (DirectX/NVIDIA/AMD), Crash-Dumps, Fehlerberichte – mit Dateivorschau · Große-Dateien-Finder |
| **Restore Center** | Änderungsprotokoll, Einzel-/Sitzungs-/Komplett-Undo, Export/Import, Windows-Wiederherstellungspunkt |

### Ehrliche Grenzen
- **FPS/Frametimes** werden nicht gemessen (braucht PresentMon o. Ä.).
- **GPU-Livewerte** nur für NVIDIA (über `nvidia-smi` aus dem Treiber). AMD/Intel: Modell, Treiber, VRAM statisch.
- **CPU-Temperatur** ist unter Windows ohne Kernel-Treiber nicht zuverlässig lesbar – WRATH installiert bewusst keinen.
- Mauspolling-Rate und DPC-Latenz sind nicht zuverlässig messbar → Hinweise statt erfundener Werte.

---

## Sicherheit
- App läuft **ohne Adminrechte**. Systemweite Änderungen (HKLM, DNS, Wiederherstellungspunkt) fragen einzeln per UAC.
- Frontend erreicht nur 56 fest registrierte, validierte Commands – keine Shell, kein Dateisystemzugriff.
- Änderungs-Journal: `%APPDATA%\com.nexustweaks.app\change-journal.json` (wird vor jeder Änderung geschrieben).

## Entwicklung
```powershell
npm run tauri:dev                     # App mit Hot-Reload
npm run typecheck                     # TypeScript
cargo test --manifest-path src-tauri/Cargo.toml   # Rust-Tests
sh src-tauri/scripts/test-logic.sh    # nur Logikschicht (ohne Abhängigkeiten)
```
Fortschritt & Fahrplan: [docs/ENTWICKLUNG.md](docs/ENTWICKLUNG.md). Siehe auch [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) und [docs/TESTING.md](docs/TESTING.md).
