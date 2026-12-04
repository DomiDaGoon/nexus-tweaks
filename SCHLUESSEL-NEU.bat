@echo off
chcp 65001 >nul
title WRATH TWEAKS - Neuen Update-Schluessel erstellen
cd /d "%~dp0"
echo.
echo  Erstellt einen NEUEN Update-Schluessel mit zufaelligem Passwort.
echo  Der alte Schluessel im Ordner keys wird dabei ersetzt.
echo.
pause

where node >nul 2>nul
if errorlevel 1 goto :nonode
if exist node_modules goto :gen
echo  Installiere Pakete - einmalig...
call npm install

:gen
if exist keys rmdir /s /q keys
mkdir keys
for /f "delims=" %%p in ('powershell -NoProfile -Command "[guid]::NewGuid().ToString('N')"') do set "PW=%%p"
<nul set /p="%PW%" > "keys\passwort.txt"
call npx tauri signer generate --ci -f -p "%PW%" -w "%~dp0keys\nexus-updater.key" > "keys\ausgabe.txt" 2>&1
set "PW="
if exist "keys\nexus-updater.key.pub" goto :ok
echo  [FEHLER] Kein Schluessel erzeugt. Details stehen in keys\ausgabe.txt
goto :end

:nonode
echo  [FEHLER] Node.js wurde nicht gefunden.
goto :end

:ok
echo  FERTIG. Neuer Schluessel und Passwort liegen im Ordner "keys".
echo  Beides ist geheim - niemals weitergeben oder irgendwo einfuegen ausser bei GitHub.

:end
echo.
pause
