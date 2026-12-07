# WRATH TWEAKS 2.0 – Entwicklungs-Checkliste

Zentrale Fortschrittsdatei. Eine neue Sitzung liest **nur diese Datei + ARCHITECTURE.md** und kann weitermachen.

Status: `NOT STARTED` · `IN PROGRESS` · `IMPLEMENTED` · `TESTING` · `TESTED` · `BLOCKED`
„TESTED“ heißt: auf echtem Windows ausgeführt. Code, der nur kompiliert und unit-getestet ist, steht auf `IMPLEMENTED`.

## Phase 0 – Bestandsaufnahme (abgeschlossen, Stand 1.1.0)

| Bereich | Ist-Zustand |
|---|---|
| Architektur | Tauri 2.13 · Rust-Backend · React 19 + TypeScript + Vite 6 + Tailwind 4 |
| Daten | Keine Datenbank. JSON-Dateien im App-Datenordner `%APPDATA%\com.nexustweaks.app\`: `settings.json`, `change-journal.json`, `benchmarks.json`, `game-backups\` |
| Module | 13 Seiten, 58 IPC-Commands (Stand 1.3.2) |
| Tweaks | 26 Tweaks in `src-tauri/src/logic/tweaks.rs`, Profile ebd. |
| Backup/Restore | `safety/` – Journal vor jeder Änderung, Verifikation, Auto-Rollback, Undo einzeln/Sitzung/alles |
| Update-System | `tauri-plugin-updater`, signiert (minisign), Endpoint `github.com/DomiDaGoon/nexus-tweaks/releases/latest/download/latest.json`. Release-Workflow `.github/workflows/release.yml` startet automatisch, wenn sich `src-tauri/tauri.conf.json` auf `main` ändert. Secrets: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` |
| Tests | 36 Rust-Unit-Tests (Logikschicht), TypeScript-Typecheck, beides in CI |
| Bekannte Grenzen | Keine FPS-Messung, GPU-Live nur NVIDIA, keine CPU-Temperatur |

### Update-Risiken (wichtig für jede Version)
- Ein Update über eine **umbenannte** Vorversion legt keine Startmenü-Verknüpfung an (NSIS-Update-Modus) → `migrate::ensure_start_menu_shortcut` (ab 1.3.1).
- **App-ID `com.nexustweaks.app` NIE ändern** – daran hängen Datenordner und Updater-Kontinuität.
- **Updater-Pubkey und Endpoint NIE ändern**, sonst erhalten installierte Versionen keine Updates mehr.
- Versionsnummer immer in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` gleichzeitig erhöhen.
- **Nur NSIS bauen** (`bundle.targets = ["nsis"]`, `updaterJsonPreferNsis: true`). Ein MSI-Update würde eine zweite Installation anlegen.
- Neue Felder in `Settings` immer mit Standardwert (`#[serde(default)]` ist gesetzt) → alte `settings.json` bleibt lesbar.

## Fahrplan (jede Zeile = eigenes In-App-Update)

| Version | Inhalt | Status |
|---|---|---|
| 1.2.0–1.2.2 | Phase 5: Rebranding WRATH TWEAKS, Logo, Startbildschirm, Migration der NEXUS-Installation | TESTED (1.2.2-Logo: Test ausstehend) |
| 1.3.0–1.3.2 | Phase 2: True Stretched | ENTFERNT in 1.3.2 auf Wunsch des Nutzers (funktionierte in der Praxis nicht zufriedenstellend). Nur Undo/Absturz-Wiederherstellung bleibt. |
| 1.4.0 | Phase 3: Fortnite Potato Graphics | ENTFERNT in 1.5.0 (Nutzerwunsch); Undo bleibt |
| 1.5.0 | Mehrsprachigkeit (11 Sprachen, Standard Englisch) | IMPLEMENTED |
| 1.6.0 | Phase 1: recherchierte Tweaks (Fenster-Optimierungen, DO-Bandbreite, Edge/Chrome-Hintergrund, NTFS LastAccess, DragFullWindows), Fortnite-ICMP-Ping, Mythen | IMPLEMENTED (CI-geprüft); ICMP-Ping UNVERIFIED bis Nutzer-Test |
| 1.5.0 | Phase 1: Research-Datenbank + Tweak-Erweiterung, Unterkategorie FORTNITE ADVANCED OPTIMIZATION | NOT STARTED |
| 1.6.0 | Phase 4: Project Retrac (Recherche, Info-Seite, Erkennung, eigene Profile) | NOT STARTED |
| 1.7.0 | Phase 8: Benchmark-Erweiterung (FPS/Frametimes über PresentMon, falls vorhanden) | NOT STARTED |
| 2.0.0 | Phase 6/7/10/11: UI-Polishing, Sicherheits-Review, Testlauf, Abschlussdoku | NOT STARTED |

## Phase 5 – Rebranding (1.2.0)

| Feature | Status | Notiz |
|---|---|---|
| Produktname, Fenstertitel, EXE-Name, Installer-Metadaten | IMPLEMENTED | `productName`/`mainBinaryName` = „WRATH TWEAKS“ |
| Logo = Bild des Inhabers 1:1 (vektorisiert) | IMPLEMENTED | Quelle: `app-icon.svg` (aus dem Original nachgezeichnet); Icons via `tauri icon` im CI |
| Logo in Titelleiste, Startbildschirm, Favicon | IMPLEMENTED | `public/wrath-logo.svg`, `index.html` |
| Alle UI-/Fehlertexte, Doku, Skripte | IMPLEMENTED | Ausnahme: echter Windows-Wert `UseNexusForGameBarEnabled`, Dateiname `nexus-updater.key`, Repo-URL |
| Profil-Import alter NEXUS-Exporte | IMPLEMENTED | Format `nexus-tweaks-profile` wird weiter akzeptiert |
| Migration: alte Installation still entfernen, Autostart übernehmen | IMPLEMENTED | `src-tauri/src/migrate.rs`, einmalig, nur Release-Build |
| Update 1.1.0 → 1.2.1 über In-App-Updater inkl. Migration | TESTED | Vom Nutzer bestätigt: läuft, Daten erhalten |

## Phase 2 – True Stretched (1.3.0) – ENTFERNT in 1.3.2

Erhalten: `platform/display.rs` (Lesen/Setzen/Zurücksetzen), `Target::DisplayMode` in der Safety-Engine (Undo alter Journal-Einträge), `stretched::recover` (Merkdatei). **Nicht wieder einbauen ohne ausdrücklichen Wunsch.**


| Feature | Status | Notiz |
|---|---|---|
| Display-Erkennung (Monitore, Adapter, aktuell/gespeichert/nativ, Modi) | IMPLEMENTED | `platform/display.rs`, Win32 `EnumDisplayDevicesW`/`EnumDisplaySettingsExW`; CI-kompiliert |
| Presets (eingebaut + eigene, Kategorien, Favoriten, Import/Export) | IMPLEMENTED | `logic/display.rs` (Tests), Speicherung in `settings.json` |
| Safe-Apply (CDS_TEST → dynamisch → 15-s-Watchdog → Revert) | IMPLEMENTED | `stretched.rs`; Merkdatei `display-pending.txt` für Absturzfall |
| Dauerhaft speichern über Safety-Engine (Undo im Restore Center) | IMPLEMENTED | `Target::DisplayMode`, liest `ENUM_REGISTRY_SETTINGS` |
| Windows-Skalierung (DM_DISPLAYFIXEDOUTPUT) | IMPLEMENTED | Treiberabhängig – viele Treiber ignorieren es; Anleitung für Treiber-Panel vorhanden |
| Neue Custom Resolutions anlegen | BLOCKED | Keine dokumentierte Windows-API; nur im Treiber-Panel möglich → Anleitung |
| Tab „Alle Modi“ (jede angebotene Auflösung) | IMPLEMENTED | 1.3.1 – nach Nutzer-Feedback |
| Native Auflösung exakt (bevorzugter EDID-Modus) | NOT STARTED | Bisher größte angebotene; mit DSR/VSR falsch → QueryDisplayConfig prüfen |
| Monitor-Modellname | IMPLEMENTED | Oft generisch („Generic PnP Monitor“), EDID-Auslesen wäre Folgearbeit |

## Nächster konkreter Schritt
1. Phase 1 (Research + neue Tweaks, Unterkategorie FORTNITE ADVANCED OPTIMIZATION), danach Phase 4 (Project Retrac: nur Erkennung/Info/Profile).

## Mehrsprachigkeit (ab 1.5.0)
- Quelltext-Sprache ist **Englisch** (Frontend und Rust). Übersetzungen: `src/locales/<code>.ts` – Wörterbuch „englischer Text → Übersetzung“.
- Im Frontend jeden sichtbaren Text mit `t("English text", { platzhalter })` ausgeben; Texte aus dem Backend beim Anzeigen ebenfalls durch `t()` schicken.
- Fehlt eine Übersetzung, erscheint automatisch Englisch. Neue Texte deshalb immer zusätzlich in `de.ts` (und möglichst allen Sprachen) eintragen.
- Gewählte Sprache: `localStorage["wrath.lang"]`; Umschalten lädt das Fenster neu.

## Recherche-Notizen (1.6.0)
- Bewusst NICHT umgesetzt (kein Beleg oder Standard bereits optimal): SystemResponsiveness=0 (laut Microsoft auf 20 geklemmt), Win32PrioritySeparation (Client-Standard 2 = kurz/variabel/max. Boost), WLAN-Energiesparen im Netzbetrieb (Standard bereits „Maximale Leistung“ → No-Op), Core Parking (kann AMD-X3D-Optimierung stören, Standardwerte nicht sicher belegt), TCP/Nagle-Keys.
- Quellen: Microsoft Learn (MMCSS, Delivery-Optimization-Referenz, fsutil behavior, Edge-Richtlinien), Microsoft Support (Optimizations for windowed games), Epic Help („Fortnite latency and ping troubleshooting“), Google Chrome Enterprise Policy.

## Makros (1.7.0)
- `logic/macros.rs`: reine Engine (Hold/Tap, Verzögerung, Blockieren, App-Filter, Auto-Repeat-Schutz), mit Tests.
- `macros.rs`: Low-Level-Keyboard-Hook (`WH_KEYBOARD_LL`) in eigenem Thread mit Message-Loop; SendInput (Scancode) aus einem Worker-Thread, damit der Hook sofort zurückkehrt. Injizierte Events werden ignoriert. Hook läuft nur, wenn Makros an sind; Konfiguration in `macros.json`. Einschalten erfordert eine aktive Lizenz.
- UNVERIFIZIERT: Verhalten in Spielen mit Kernel-Anti-Cheat (manche blockieren simulierte Eingaben); Programme mit Adminrechten sehen keine Eingaben aus einer nicht erhöhten App (UIPI).

## Crosshair Lab (1.6.3)
- Datenmodell `src/lib/crosshair/model.ts` (Format-Version, Validierung aller Importe), ein Renderer `render.ts` (SVG) für Designer, Vorschaubilder, Export und Overlay.
- Bibliothek: `crosshairs.json` im App-Datenordner (Commands `crosshair_lib_get/save`), Export über Speichern-Dialog (`crosshair_export`).
- Overlay: `overlay.rs` – zweites Fenster `overlay` (transparent, ohne Rahmen, always-on-top, `set_ignore_cursor_events`), lädt dasselbe Bundle und rendert nur das SVG (`CrosshairOverlayView`). Hotkey: `hotkey.rs` mit `RegisterHotKey`.
- Schließt das Hauptfenster, beendet sich die App (Overlay hält sie nicht am Leben).
- UNVERIFIZIERT bis zum Test auf Windows: Transparenz des Overlay-Fensters, Durchklicken, Hotkey, Verhalten bei mehreren Bildschirmen/DPI.
- Offen: Animation Studio, Draw-Layer, Gruppen, Collections/Profile, Discover (mit Backend-Schnittstelle).
