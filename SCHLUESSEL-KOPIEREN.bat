@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist "keys\nexus-updater.key" goto :missing
if not exist "keys\passwort.txt" goto :missing

clip < "keys\nexus-updater.key"
echo.
echo  SCHRITT 1: Der geheime SCHLUESSEL ist in der Zwischenablage.
echo  Bei GitHub das Secret  TAURI_SIGNING_PRIVATE_KEY  bearbeiten,
echo  Feld leeren, mit Strg+V einfuegen, "Update secret" klicken.
echo.
echo  Danach hier eine Taste druecken...
pause >nul

clip < "keys\passwort.txt"
echo.
echo  SCHRITT 2: Das PASSWORT ist jetzt in der Zwischenablage.
echo  Bei GitHub "New repository secret":
echo    Name:   TAURI_SIGNING_PRIVATE_KEY_PASSWORD
echo    Secret: mit Strg+V einfuegen, "Add secret" klicken.
echo.
echo  Danach hier eine Taste druecken...
pause >nul
echo leer| clip
echo  Zwischenablage geleert. Fertig!
goto :end

:missing
echo  [FEHLER] Schluessel oder Passwort fehlt. Bitte zuerst SCHLUESSEL-NEU.bat ausfuehren.
:end
echo.
pause
