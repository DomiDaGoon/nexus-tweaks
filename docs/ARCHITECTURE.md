# Architektur

```
src/                         React-Frontend
├─ lib/ipc.ts                einzige Brücke zum Backend (typisiert, keine Mock-Daten)
├─ lib/app-context.tsx       Einstellungen, Navigation, Systeminfo für alle Seiten
├─ components/ui/feedback    Toasts, Bestätigungsdialoge, Modals
├─ hooks/                    useLiveMetrics (Polling + Auto-Pause), useLoad
└─ pages/                    13 Module

src-tauri/src/
├─ commands/     IPC-Oberfläche (56 Commands, jede Eingabe validiert)
├─ logic/        std-only, getestet: Tweak-Katalog & Profile, Spielekatalog, powercfg-/VDF-/ACF-/Riot-/nvidia-smi-Parser,
│                DNS-Paket-Codec, Latenzstatistik, Validierung, CP850, Base64
├─ platform/     Prozessaufrufe ohne Fenster, UAC-Erhöhung (-EncodedCommand), Registry (winreg), powercfg
├─ safety/       Journal + Engine: lesen → sichern → ändern → verifizieren → (Rollback) → Undo
├─ service.rs    Tweaks, Profile/Gaming Mode, Energieschemata, OPTIMIZE-Analyse
├─ hardware/     sysinfo + WMI
├─ monitoring/   Live-Werte, GPU (nvidia-smi, 2-s-Cache), Prozesse
├─ network.rs    Adapter (Registry), DNS lesen/setzen (netsh via UAC), TCP-Latenz, DNS-Benchmark (UDP)
├─ startup.rs    Autostart via StartupApproved (wie Task-Manager)
├─ cleaner.rs    Scan → Vorschau → Löschen nur gescannter Dateien in kanonischen Wurzeln
├─ games.rs      Steam/Epic/Riot-Erkennung, Config-Backups, GPU-Präferenz
├─ benchmark.rs  Systemlast-, CPU-, Speichertests
├─ watcher.rs    optionale Auto-Profilaktivierung (5-s-Takt, nur wenn eingeschaltet)
└─ store.rs      settings.json
```

## Entscheidungen

**Journal als JSON statt SQLite.** Das Änderungsprotokoll ist klein (≤ einige hundert Einträge) und muss vor jeder Änderung atomar auf der Platte liegen (`write tmp → rename`). JSON vermeidet eine native SQLite-Abhängigkeit und ist für Nutzer lesbar/exportierbar.

**Undo-Ziel wird aufgelöst.** Energieoptionen gelten pro Schema. Beim Anwenden wird „aktives Schema“ durch die konkrete GUID ersetzt, damit Undo auch nach einem Planwechsel das richtige Schema trifft. Profile wechseln deshalb zuerst das Schema und setzen danach die Energieoptionen.

**Verifikation nach jeder Änderung.** Der neue Wert wird zurückgelesen; weicht er ab, wird automatisch zurückgerollt und der Eintrag als `failed` markiert. Beim Start werden `pending`-Einträge (Absturz) zu `interrupted` und bleiben rückgängig machbar.

**UAC nur pro Aktion.** HKLM-Schreibzugriffe laufen über `reg.exe`, DNS über `netsh`, jeweils via `Start-Process -Verb RunAs` mit Base64-kodiertem Skript (keine Quoting-Lücken). Werte werden vorher validiert (keine Anführungszeichen, IPv4-Format, bekannte Adapter).

**Kein Dauer-Polling.** Live-Daten nur auf Seiten, die sie zeigen; Pause bei minimiertem Fenster; nvidia-smi höchstens alle 2 s; der Auto-Gaming-Thread schläft, solange die Funktion aus ist.

**Was bewusst fehlt.** TCP/Nagle-„Ping-Tweaks“, Defender/Firewall-Abschaltung, Dienste deaktivieren, Übertakten/Undervolting, Treiber-Downloads, Kernel-Treiber für Sensoren. Die Analyse führt die ersten beiden explizit als „Nicht empfohlen“ auf.
