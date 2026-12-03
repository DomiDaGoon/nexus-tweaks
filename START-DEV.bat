@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist node_modules call npm install
if not exist src-tauri\icons\icon.ico call npx tauri icon app-icon.png
call npm run tauri:dev
pause
