@echo off
chcp 65001 >nul
title WRATH TWEAKS - Build
cd /d "%~dp0"
echo.
echo  =============================================
echo   WRATH TWEAKS - Installer bauen
echo  =============================================
echo.

where node >nul 2>nul || (echo [FEHLER] Node.js fehlt. Bitte zuerst SETUP-TOOLS.bat ausfuehren. & pause & exit /b 1)
where cargo >nul 2>nul || (echo [FEHLER] Rust fehlt. Bitte zuerst SETUP-TOOLS.bat ausfuehren und das Fenster neu oeffnen. & pause & exit /b 1)

echo [1/4] Pakete installieren (beim ersten Mal einige Minuten)...
call npm install || goto :error

echo [2/4] App-Icons erzeugen...
call npx tauri icon app-icon.png || goto :error

echo [3/4] Tests ausfuehren...
call cargo test --manifest-path src-tauri\Cargo.toml || goto :error

echo [4/4] Installer bauen (beim ersten Mal 5-15 Minuten)...
call npm run tauri:build || goto :error

echo.
echo  FERTIG! Der Installer liegt hier:
echo  src-tauri\target\release\bundle\nsis\
echo.
start "" "src-tauri\target\release\bundle\nsis"
pause
exit /b 0

:error
echo.
echo  [FEHLER] Der Build ist fehlgeschlagen. Bitte die Meldung oben kopieren.
pause
exit /b 1
