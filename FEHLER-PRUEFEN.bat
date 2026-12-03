@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo Pruefe den Code... (ca. 1-2 Minuten)
cargo check --manifest-path src-tauri\Cargo.toml --message-format short > fehler.txt 2>&1
echo.
echo Fertig. Die Datei fehler.txt wurde erstellt.
echo Du kannst dieses Fenster schliessen und Claude Bescheid sagen.
pause
