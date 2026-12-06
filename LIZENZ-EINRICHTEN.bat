@echo off
chcp 65001 >nul
title WRATH TWEAKS - Lizenz einrichten
cd /d "%~dp0"
echo.
echo  =============================================
echo   WRATH TWEAKS - Lizenzsystem einrichten (nur EINMAL)
echo  =============================================
echo.
where cargo >nul 2>nul || (echo [FEHLER] Rust fehlt. Zuerst SETUP-TOOLS.bat & pause & exit /b 1)
cargo run --release --quiet --manifest-path tools\keygen\Cargo.toml -- init
if errorlevel 1 goto :end
echo.
echo  FERTIG. Sag Claude im Chat einfach: "fertig".
echo  Den Ordner "keys" NIEMALS hochladen oder weitergeben - auf einem USB-Stick sichern!
:end
echo.
pause
