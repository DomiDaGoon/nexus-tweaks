@echo off
chcp 65001 >nul
title NEXUS TWEAKS - Update
cd /d "%~dp0"
echo.
echo  =============================================
echo   NEXUS TWEAKS - Update installieren
echo  =============================================
echo.

where cargo >nul 2>nul || (echo [FEHLER] Rust fehlt. & pause & exit /b 1)

echo [1/3] Neue Version bauen (meist 1-5 Minuten)...
call npm install --no-audit --no-fund >nul 2>&1
if not exist src-tauri\icons\icon.ico call npx tauri icon app-icon.png >nul
call npm run tauri:build
if errorlevel 1 goto :error

set "SETUP="
for /f "delims=" %%f in ('dir /b /o:d "src-tauri\target\release\bundle\nsis\*-setup.exe" 2^>nul') do set "SETUP=src-tauri\target\release\bundle\nsis\%%f"
if not defined SETUP goto :error

echo [2/3] Laufende App schliessen...
taskkill /IM "NEXUS TWEAKS.exe" /F >nul 2>&1
taskkill /IM "nexus-tweaks.exe" /F >nul 2>&1
timeout /t 2 /nobreak >nul

echo [3/3] Update installieren (Einstellungen und Protokoll bleiben erhalten)...
"%SETUP%" /S
if errorlevel 1 goto :error
timeout /t 3 /nobreak >nul

if exist "%LOCALAPPDATA%\NEXUS TWEAKS\NEXUS TWEAKS.exe" (
  start "" "%LOCALAPPDATA%\NEXUS TWEAKS\NEXUS TWEAKS.exe"
) else if exist "%LOCALAPPDATA%\NEXUS TWEAKS\nexus-tweaks.exe" (
  start "" "%LOCALAPPDATA%\NEXUS TWEAKS\nexus-tweaks.exe"
) else (
  echo Update installiert. Bitte NEXUS TWEAKS ueber das Startmenue oeffnen.
)

echo.
echo  FERTIG - NEXUS TWEAKS ist aktualisiert.
timeout /t 5
exit /b 0

:error
echo.
echo  [FEHLER] Update fehlgeschlagen. Bitte FEHLER-PRUEFEN.bat ausfuehren
echo  und Claude "fertig" schreiben.
pause
exit /b 1
