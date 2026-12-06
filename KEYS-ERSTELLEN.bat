@echo off
chcp 65001 >nul
title WRATH TWEAKS - Keys erstellen
cd /d "%~dp0"
echo.
echo  =============================================
echo   WRATH TWEAKS - Lizenz-Keys erstellen
echo  =============================================
echo.
where cargo >nul 2>nul || (echo [FEHLER] Rust fehlt. Zuerst SETUP-TOOLS.bat & pause & exit /b 1)
set "ANZAHL="
set /p ANZAHL= Wie viele Keys? (z. B. 50): 
if not defined ANZAHL set "ANZAHL=10"
cargo run --release --quiet --manifest-path tools\keygen\Cargo.toml -- gen %ANZAHL%
if errorlevel 1 goto :end
echo.
echo  Die Keys liegen im Ordner "keys" (eine Zeile = ein Key).
start "" explorer "%~dp0keys"
:end
echo.
pause
