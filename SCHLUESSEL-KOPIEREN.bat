@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist "keys\nexus-updater.key" goto :missing
clip < "keys\nexus-updater.key"
echo.
echo  Der GEHEIME Update-Schluessel ist jetzt in der Zwischenablage.
echo  Fuege ihn bei GitHub als Secret TAURI_SIGNING_PRIVATE_KEY mit Strg+V ein.
echo  Danach bitte irgendetwas anderes kopieren, damit er nicht in der Zwischenablage bleibt.
goto :end
:missing
echo  [FEHLER] keys\nexus-updater.key nicht gefunden.
:end
echo.
pause
