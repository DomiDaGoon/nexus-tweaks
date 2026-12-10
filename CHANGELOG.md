# Changelog

## 1.7.0 – Lizenz
- **Lizenz-Key**: Beim ersten Start wird einmalig ein Key abgefragt (offline geprüft). Danach nie wieder, auch nicht nach Updates.
- Makros lassen sich nur mit aktivierter Lizenz einschalten.

## 1.6.8 – Fadenkreuz nur im Spiel
- Crosshair Lab → Overlay: neue Einstellung **„Nur anzeigen in“** (Überall / alle meine Spiele / ein bestimmtes Spiel / anderes Programm).
- Ein Hintergrund-Thread prüft ~7× pro Sekunde das Vordergrundfenster und blendet das Fadenkreuz außerhalb des Spiels aus.
- Das Overlay-Fenster bleibt dabei offen und wird nur leer gezeichnet – das Spiel verliert nie den Fokus.

## 1.6.7 – Tempo pro Taste
- Spam-Makros: **Jede gespammte Taste hat ihren eigenen Abstand in ms** (1–1000 ms). Beispiel: P halten → F alle 1 ms, G alle 3 ms.
- Jede Taste läuft in eigenem Takt (eigener Thread), Schnellwahl „Alle Tasten“ 1/5/10/16/33/50/100 ms.
- Unter 3 ms werden Drücken und Loslassen direkt hintereinander gesendet. Hinweis in der App: Spiele lesen Eingaben meist nur einmal pro Frame.
- Ältere Spam-Makros (ein Tempo für alle) laufen unverändert weiter.

## 1.6.6 – Spam-Makros
- Makros: neuer Modus **„Spammen solange gedrückt“**. Solange die Auslösetaste gehalten wird, werden die Tasten immer wieder kurz gedrückt.
- Geschwindigkeit 1–50 pro Sekunde (Regler + Schnellwahl 5/10/15/20/30/50).
- Die Auslösetaste darf selbst die gespammte Taste sein (E hält → E wird gespammt); dann wird die echte Taste blockiert, damit das Spiel nur die Spam-Drücke sieht.
- Läuft in eigenem Thread mit festem Takt, stoppt sofort beim Loslassen und beim Ausschalten der Makros.

## 1.6.5 – Autostart
- Settings → Behaviour: **„Mit Windows starten“** öffnet WRATH TWEAKS jetzt normal im Vordergrund.
- Neue Unteroption **„Minimiert starten“** (vorher immer minimiert; bestehende Einstellungen bleiben erhalten).
- Eintrag liegt unter HKCU\…\Run (keine Adminrechte nötig) und wird beim Ausschalten wieder entfernt.

## 1.6.4 – Fadenkreuz pro Waffentaste
- Crosshair Lab → Overlay: **Fadenkreuz pro Waffentaste** (bis zu 16). Beispiel: E → Pump-Fadenkreuz, 1 → AR-Fadenkreuz.
- Die Taste wird nur mitgelesen und geht normal ans Spiel (kein Blockieren, keine simulierten Eingaben). Optional nur in einem bestimmten Spiel aktiv.
- Teilt sich den Tastatur-Hook mit den Makros; der Hook läuft nur, solange eins von beiden aktiv ist.
- Grenzen: nur Tastatur; Waffenwechsel per Mausrad oder automatisch im Spiel werden nicht erkannt.

## 1.6.3 – Crosshair Lab
- Neuer Tab **Crosshair Lab** mit Overview, Designer, My Crosshairs und Overlay.
- **Designer**: Linien oben/unten/links/rechts einzeln (Länge, Dicke, Abstand, Position, Drehung, Farbe, Deckkraft, Umriss, Leuchten, Unschärfe), Mittelpunkt (Kreis/Quadrat/Raute), 14 Formen inkl. Radial (3–8 Arme) und eigenem Polygon mit ziehbaren Punkten, Text- und Bild-Ebenen (PNG/JPEG/WebP/GIF, max. 2 MB).
- Ebenen: sichtbar/gesperrt, umbenennen, duplizieren, Reihenfolge per Drag-and-drop, Mehrfachauswahl, gemeinsames Bearbeiten.
- Fläche: Zoom (Mausrad), Verschieben (mittlere Maustaste), Ziehen, Größe über Eckgriff, Drehen über Griff, Auswahlrahmen, Rechtsklickmenü, Raster, Einrasten, Hilfslinien, Hintergründe. Tastenkürzel Strg+Z/Y/C/V/D/A, Entf, Pfeiltasten.
- **My Crosshairs**: automatisch gespeichert, Suche, Sortierung, Favoriten, Raster-/Listenansicht, Duplizieren, Umbenennen, Löschen, Export als PNG/SVG/JSON, JSON-Import mit Prüfung und Vorschau.
- **Desktop-Overlay**: transparentes, randloses, durchklickbares Fenster immer im Vordergrund; Bildschirmwahl, Versatz, Größe 25–400 %, globaler Hotkey (Standard Strg+Umschalt+X). Keine Eingriffe ins Spiel. Nicht sichtbar in exklusivem Vollbild.
- Noch nicht enthalten (folgt): Animationen, Freihand-Zeichnen, Gruppen, Sammlungen/Profile, Discover.

## 1.6.2 – Was ist neu
- Nach jedem Update zeigt die App einmalig ein Fenster **„Was ist neu“** mit den Neuerungen (mit „Öffnen“-Knopf direkt zum passenden Tab).
- Jederzeit wieder aufrufbar unter **Settings → Updates & about → What’s new**.
- Pflege: Neue Einträge in `src/lib/whatsnew.ts` (englisch, übersetzt über die Sprachdateien).

## 1.6.1 – Makros
- Neuer Tab **Macros**: Lege eine Auslösetaste fest (z. B. F) und Tasten, die zusätzlich gedrückt werden (z. B. G).
  - Modi: *Zusammen halten* (Zusatztasten bleiben gedrückt, solange die Taste gehalten wird) oder *Einmal tippen*.
  - Optional: Verzögerung, Originaltaste blockieren (Umbelegung), nur in einem bestimmten Spiel/Programm aktiv.
  - Läuft nur, wenn eingeschaltet; nur echte Tastendrücke lösen aus (keine Endlosschleifen). Keine Änderung an Spieldateien oder Anti-Cheat.
  - Hinweis: In vielen kompetitiven Spielen/Turnieren sind Makros verboten.

## 1.6.0 – Recherchierte Tweaks, Ping & Fortnite
- Neue Tweaks (alle mit Backup, Prüfung und Undo):
  - **Optimierungen für Fensterspiele** (Windows 11, offizieller Schalter; ändert nur dieses eine Feld, VRR/Auto-HDR bleiben unberührt).
  - **Hintergrund-Downloads von Updates begrenzen** (offizielle Delivery-Optimization-Richtlinie, 10 %) – gegen Ping-Spitzen durch Windows Update.
  - **Microsoft Edge** und **Google Chrome**: kein Hintergrundbetrieb (offizielle Browser-Richtlinien).
  - **NTFS-Zeitstempel „Letzter Zugriff“ aus**, **Fensterinhalt beim Ziehen aus**.
- Neue Kategorie **Network** in den Windows Tweaks.
- **Fortnite-Server-Ping**: Network → Fortnite servers testet per ICMP die offiziellen Epic-Endpunkte (EU, NA, BR, ME, Asien, OCE) mit Ø, Min/Max, Jitter und Verlust.
- Fortnite-Tipps in Game Profiles um Epics offizielle Ping-Empfehlungen ergänzt.
- OPTIMIZE MY PC erklärt zwei weitere verbreitete Mythen (SystemResponsiveness = 0, Win32PrioritySeparation) – mit Quelle, warum WRATH sie nicht anbietet.
- Alle neuen Texte in allen 11 Sprachen.

## 1.5.0 – Sprachen
- Neue Spracheinstellung unter **Settings → Language**: English, Deutsch, Español, Français, Italiano, Português (Brasil), Polski, Türkçe, Русский, Українська, Nederlands.
- Standardsprache ist jetzt **Englisch** (auch nach dem Update – in den Settings jederzeit umstellbar).
- Die gesamte Oberfläche, Tweak-Namen, Beschreibungen, Hinweise und Fehlermeldungen werden übersetzt; einige ausführliche technische Erklärungen (Registry-Pfade) gibt es nur auf Englisch und Deutsch.
- Fortnite Potato Graphics wurde auf Wunsch wieder entfernt. Bereits gemachte Änderungen lassen sich weiterhin im Restore Center rückgängig machen.

## 1.4.0 – Fortnite Potato Graphics
- Neues Modul **Fortnite Potato**: Profile Standard Performance, Low Graphics, Potato, Ultra Low und Custom.
- Vorschau aller Änderungen (aktueller Wert → neuer Wert) mit Auswahl pro Einstellung.
- Ändert ausschließlich vorhandene Schlüssel in `GameUserSettings.ini`; vorher automatische Komplettsicherung, jede Änderung zusätzlich einzeln im Restore Center rückgängig machbar.
- Warnt, wenn Fortnite läuft oder die Datei schreibgeschützt ist (Schreibschutz kann entfernt, aber nie gesetzt werden).
- Anleitung für den offiziellen Performance-Render-Modus und das Abwählen der HD-Texturen im Launcher.
- Keine Spieldateien, keine Anti-Cheat-Komponenten. Wirkung auf FPS: UNVERIFIED (hängt von der Hardware ab).

## 1.3.2
- True Stretched wurde auf Wunsch wieder entfernt. Bereits dauerhaft gespeicherte Auflösungen lassen sich weiterhin im Restore Center rückgängig machen.

## 1.3.1
- Fehlende Startmenü-Verknüpfung wird automatisch angelegt (fehlte nach dem Wechsel von NEXUS zu WRATH).
- True Stretched: neuer Tab „Alle Modi“ – jede vom Treiber angebotene Auflösung auswählbar, inkl. Markierung „gespeichert/aktuell“.
- „Native“ heißt jetzt ehrlich „Größte angebotene“ (bei DSR/VSR ist das nicht die echte native Auflösung).

## 1.3.0 – True Stretched
- Neues Modul **True Stretched**: Bildschirme erkennen (auch mehrere), aktuelle/gespeicherte/native Auflösung, alle vom Treiber angebotenen Modi.
- Preset Library: Popular Stretched, 4:3, 5:4, 16:10, Low Resolution, Native, Custom und eigene Kategorien – speichern, bearbeiten, löschen, Favoriten, Import/Export.
- Eigene Auflösungen mit Live-Berechnung (Seitenverhältnis, Pixel, Streckung, Unterstützung).
- Sicheres Anwenden: erst vorübergehend, 15-Sekunden-Bestätigung, automatische Rückstellung im Backend, Wiederherstellung nach Absturz. „Dauerhaft“ landet im Restore Center (Undo).
- Anleitungen für GPU-Skalierung und eigene Auflösungen (NVIDIA/AMD/Intel) sowie Hinweise für Spiele.

## 1.2.2
- Logo: jetzt exakt das WRATH-Logo des Inhabers (gestochen scharf nachgezeichnet) – App-Icon, Titelleiste, Startbildschirm.

## 1.2.1
- Updates nutzen jetzt immer den EXE-Installer (wie bei der Erstinstallation). Kein MSI mehr.

## 1.2.0 – WRATH TWEAKS
- Neuer Name: **WRATH TWEAKS** – neues Logo, Startbildschirm, überall einheitlich.
- Die alte NEXUS-TWEAKS-Installation wird beim ersten Start automatisch entfernt. Einstellungen, Änderungsprotokoll, Backups und Benchmarks bleiben erhalten.
- Autostart (falls aktiv) wird übernommen.
- Profil-Exporte aus NEXUS TWEAKS lassen sich weiterhin importieren.

## 1.1.0
- Automatische Updates: NEXUS prüft beim Start auf neue Versionen und installiert sie nach Bestätigung (signiert, aus GitHub Releases).
- Build-Fehler bei der Energieschema-Liste behoben.
- Skripte: SCHLUESSEL-ERSTELLEN.bat, FEHLER-PRUEFEN.bat, UPDATE.bat.

## 1.0.0
- Erste Version mit allen 13 Modulen.
