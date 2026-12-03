# Tests

## Automatisch
| Bereich | Wie | Stand |
|---|---|---|
| Logikschicht (36 Tests: Katalog-Konsistenz, Profile ohne Admin-Tweaks, Statuslogik, powercfg-Parser DE, VDF/ACF/Riot, DNS-Codec, Jitter/Verlust, CP850, Base64, Validierung, nvidia-smi, Spielekatalog) | `cargo test` / `scripts/test-logic.sh` | ✅ grün |
| Rust-Typprüfung inkl. Windows-Pfade | `cargo test` in CI auf `windows-latest` | in CI |
| TypeScript | `npm run typecheck` | in CI |

## Manuell auf Windows 10 und 11 (vor jedem Release)
Jede Zeile: ausführen → Ergebnis prüfen → im Restore Center rückgängig machen → prüfen, dass der alte Wert zurück ist.

- [ ] App startet ohne Adminrechte, Dashboard zeigt CPU/RAM/Laufwerke; NVIDIA: GPU-Werte; sonst „nicht verfügbar“ mit Grund
- [ ] OPTIMIZE MY PC: Analyse listet Empfehlungen; Auswahl anwenden; Restore Center zeigt Sitzung; „Sitzung rückgängig“
- [ ] Jeder HKCU-Tweak: Apply → Status „Optimiert“ → Undo → „Windows-Standard“
- [ ] HKLM-Tweak (HAGS): UAC erscheint; Abbrechen → Fehlermeldung, nichts geändert; Bestätigen → angewendet
- [ ] Energieoptionen (USB, PCIe, Prozessor, Festplatte): Wert in `powercfg /q` prüfen
- [ ] Energieschema wechseln, Höchstleistung/Ultimativ hinzufügen
- [ ] Autostart-Eintrag deaktivieren → Task-Manager zeigt „Deaktiviert“ → Undo
- [ ] APPLY GAMING MODE → Banner in der Titelleiste → Beenden setzt alles zurück
- [ ] Auto-Profil: Spiel starten → Toast „Profil aktiviert“; Spiel beenden → Toast „zurückgesetzt“
- [ ] Spielerkennung Steam/Epic/Riot; eigenes Spiel per Dateiauswahl; Config-Backup und -Restore; GPU-Präferenz in Windows-Grafikeinstellungen sichtbar
- [ ] DNS: Benchmark; Profil setzen (UAC) → `ipconfig /all`; Undo → vorheriger Zustand (DHCP oder statisch)
- [ ] Latenztest mit Host und 3-Server-Vergleich
- [ ] Prozess beenden (z. B. notepad.exe); systemkritischer Prozess hat keinen Beenden-Button und wird im Backend abgelehnt
- [ ] Cleaner: Analyse, Dateivorschau, Löschen; gesperrte Dateien werden übersprungen
- [ ] Benchmarks (alle drei), Vorher/Nachher-Vergleich
- [ ] Export/Import, Wiederherstellungspunkt (UAC)
- [ ] Absturztest: App während einer UAC-Abfrage per Task-Manager beenden → Neustart zeigt Eintrag als „Unterbrochen“ → Undo funktioniert
- [ ] Deinstallation entfernt die App; Option „App-Daten löschen“ entfernt Journal/Einstellungen
