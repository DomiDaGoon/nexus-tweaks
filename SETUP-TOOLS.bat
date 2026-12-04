@echo off
chcp 65001 >nul
title WRATH TWEAKS - Entwicklungswerkzeuge installieren
echo.
echo  Installiert ueber winget (offizielle Quellen):
echo   - Node.js LTS
echo   - Rust (rustup)
echo   - Visual Studio 2022 Build Tools mit C++ (ca. 6 GB)
echo.
echo  Windows fragt dabei ggf. nach Administratorrechten.
pause

winget install -e --id OpenJS.NodeJS.LTS --accept-source-agreements --accept-package-agreements
winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

echo.
echo  Fertig. Bitte DIESES Fenster schliessen und danach BUILD.bat starten
echo  (damit die neuen Programme gefunden werden).
pause
