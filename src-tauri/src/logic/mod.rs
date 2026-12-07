//! Reine, plattformunabhängige Logik ohne externe Abhängigkeiten.
//! Alles hier ist bewusst `std`-only, damit es isoliert getestet werden kann
//! (siehe `src-tauri/scripts/test-logic.sh`).

pub mod license;
pub mod display;
pub mod dns;
pub mod games;
pub mod gpu;
pub mod ini;
pub mod launchers;
pub mod macros;
pub mod math;
pub mod net;
pub mod power;
pub mod process;
pub mod settings;
pub mod text;
pub mod tweaks;
pub mod vendor;
