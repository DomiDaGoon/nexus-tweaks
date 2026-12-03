@echo off
chcp 65001 >nul
title NEXUS TWEAKS - Update-Schluessel erstellen
cd /d "%~dp0"
echo.
echo  Erzeuge den Update-Signaturschluessel...
echo.

if exist "keys\nexus-updater.key" goto :exists

where node >nul 2>nul
if errorlevel 1 goto :nonode

if exist node_modules goto :gen
echo  Installiere Pakete - einmalig, ca. 1-2 Minuten...
call npm install

:gen
if not exist keys mkdir keys
call npx tauri signer generate --ci -w "%~dp0keys\nexus-updater.key" > "keys\ausgabe.txt" 2>&1
if exist "keys\nexus-updater.key.pub" goto :ok
echo  [FEHLER] Kein Schluessel erzeugt. Details stehen in keys\ausgabe.txt
goto :end

:exists
echo  Schluessel existiert bereits - er wird NICHT ueberschrieben.
goto :end

:nonode
echo  [FEHLER] Node.js wurde nicht gefunden. Bitte SETUP-TOOLS.bat ausfuehren.
goto :end

:ok
echo  FERTIG. Der Schluessel liegt im Ordner "keys".
echo  WICHTIG: Die Datei nexus-updater.key niemals weitergeben oder hochladen!

:end
echo.
pause
