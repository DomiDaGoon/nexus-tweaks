//! Spielerkennung, Konfigurations-Backups und GPU-Präferenz pro Spiel.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::logic::games::{custom_id, expand_env, Base, GameDef, GAMES};
use crate::logic::launchers::{acf_value, riot_install_path, steam_library_paths};
use crate::logic::tweaks::{Hive, Target, Val};
use crate::platform::{env_path, now_ms, registry};
use crate::store::CustomGame;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFile {
    pub path: String,
    pub exists: bool,
    pub is_dir: bool,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub id: String,
    pub name: String,
    pub installed: bool,
    pub custom: bool,
    pub source: Option<&'static str>,
    pub install_dir: Option<String>,
    pub exe: Option<String>,
    pub process_names: Vec<String>,
    pub configs: Vec<ConfigFile>,
    pub reflex: &'static str,
    pub anti_lag2: &'static str,
    pub tips: Vec<&'static str>,
    pub last_played_ms: Option<u64>,
    pub gpu_preference: Option<u32>,
}

fn documents() -> Option<PathBuf> {
    registry::read_string(Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders", "Personal")
        .map(PathBuf::from)
        .or_else(|| env_path("USERPROFILE").map(|p| p.join("Documents")))
}

struct Found {
    source: &'static str,
    dir: PathBuf,
    last_played_ms: Option<u64>,
}

fn steam_libraries() -> Vec<PathBuf> {
    let Some(root) = registry::read_string(Hive::Hkcu, r"Software\Valve\Steam", "SteamPath") else { return Vec::new() };
    let root = PathBuf::from(root.replace('/', "\\"));
    let mut libs = vec![root.clone()];
    if let Ok(vdf) = std::fs::read_to_string(root.join(r"steamapps\libraryfolders.vdf")) {
        for p in steam_library_paths(&vdf) {
            let pb = PathBuf::from(p);
            if !libs.contains(&pb) {
                libs.push(pb);
            }
        }
    }
    libs
}

fn find_steam(def: &GameDef, libs: &[PathBuf]) -> Option<Found> {
    for lib in libs {
        for id in def.steam_appids {
            let Ok(acf) = std::fs::read_to_string(lib.join(format!(r"steamapps\appmanifest_{id}.acf"))) else { continue };
            let Some(dir) = acf_value(&acf, "installdir") else { continue };
            let full = lib.join("steamapps").join("common").join(dir);
            if full.is_dir() {
                let lp = acf_value(&acf, "LastPlayed").and_then(|s| s.parse::<u64>().ok()).filter(|v| *v > 0).map(|s| s * 1000);
                return Some(Found { source: "steam", dir: full, last_played_ms: lp });
            }
        }
    }
    None
}

#[derive(Deserialize)]
struct EpicManifest {
    #[serde(rename = "DisplayName", default)]
    display_name: String,
    #[serde(rename = "AppName", default)]
    app_name: String,
    #[serde(rename = "InstallLocation", default)]
    install_location: String,
}

fn epic_manifests() -> Vec<EpicManifest> {
    let Some(pd) = env_path("ProgramData") else { return Vec::new() };
    let dir = pd.join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    rd.flatten()
        .filter(|e| e.path().extension().map(|x| x.eq_ignore_ascii_case("item")).unwrap_or(false))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|s| serde_json::from_str(&s).ok())
        .collect()
}

fn find_epic(def: &GameDef, manifests: &[EpicManifest]) -> Option<Found> {
    manifests.iter().find_map(|m| {
        let dn = m.display_name.to_lowercase();
        let an = m.app_name.to_lowercase();
        let hit = def.epic_match.iter().any(|k| dn.contains(k) || an.contains(k));
        let dir = PathBuf::from(&m.install_location);
        (hit && dir.is_dir()).then_some(Found { source: "epic", dir, last_played_ms: None })
    })
}

fn find_riot(def: &GameDef) -> Option<Found> {
    let product = def.riot_product?;
    let pd = env_path("ProgramData")?;
    let yaml = std::fs::read_to_string(pd.join(format!(r"Riot Games\Metadata\{product}\{product}.product_settings.yaml"))).ok()?;
    let dir = PathBuf::from(riot_install_path(&yaml)?);
    dir.is_dir().then_some(Found { source: "riot", dir, last_played_ms: None })
}

fn find_default(def: &GameDef) -> Option<Found> {
    def.default_paths.iter().find_map(|p| {
        let dir = PathBuf::from(expand_env(p, |k| std::env::var(k).ok())?);
        dir.is_dir().then_some(Found { source: "path", dir, last_played_ms: None })
    })
}

fn config_paths(def: &GameDef, install: Option<&Path>) -> Vec<PathBuf> {
    let docs = documents();
    def.configs
        .iter()
        .filter_map(|(base, rel)| {
            let b = match base {
                Base::Install => install.map(Path::to_path_buf),
                Base::LocalAppData => env_path("LOCALAPPDATA"),
                Base::RoamingAppData => env_path("APPDATA"),
                Base::Documents => docs.clone(),
                Base::UserProfile => env_path("USERPROFILE"),
            }?;
            Some(b.join(rel))
        })
        .collect()
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() && !t.is_symlink() => dir_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

fn describe_configs(paths: &[PathBuf]) -> Vec<ConfigFile> {
    paths
        .iter()
        .map(|p| ConfigFile {
            path: p.display().to_string(),
            exists: p.exists(),
            is_dir: p.is_dir(),
            bytes: if p.is_dir() { dir_size(p) } else { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) },
        })
        .collect()
}

const GPU_PREFS: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

pub fn gpu_pref_target(exe: &str) -> Target {
    Target::Reg { hive: Hive::Hkcu, path: GPU_PREFS.into(), name: exe.into() }
}

fn read_gpu_pref(exe: &str) -> Option<u32> {
    match registry::read(Hive::Hkcu, GPU_PREFS, exe) {
        Ok(Val::Sz(s)) => s
            .split(';')
            .find_map(|kv| kv.strip_prefix("GpuPreference="))
            .and_then(|v| v.parse().ok()),
        _ => None,
    }
}

pub fn detect(custom: &[CustomGame]) -> Vec<DetectedGame> {
    let libs = steam_libraries();
    let epic = epic_manifests();
    let mut out: Vec<DetectedGame> = GAMES
        .iter()
        .map(|def| {
            let found = find_steam(def, &libs).or_else(|| find_epic(def, &epic)).or_else(|| find_riot(def)).or_else(|| find_default(def));
            let install = found.as_ref().map(|f| f.dir.clone());
            let exe = install
                .as_ref()
                .and_then(|d| def.exe_rel.iter().map(|r| d.join(r)).find(|p| p.is_file()))
                .map(|p| p.display().to_string());
            DetectedGame {
                id: def.id.into(),
                name: def.name.into(),
                installed: found.is_some(),
                custom: false,
                source: found.as_ref().map(|f| f.source),
                install_dir: install.as_ref().map(|d| d.display().to_string()),
                gpu_preference: exe.as_deref().and_then(read_gpu_pref),
                exe,
                process_names: def.process_names.iter().map(|s| s.to_string()).collect(),
                configs: describe_configs(&config_paths(def, install.as_deref())),
                reflex: def.reflex.as_str(),
                anti_lag2: def.anti_lag2.as_str(),
                tips: def.tips.to_vec(),
                last_played_ms: found.and_then(|f| f.last_played_ms),
            }
        })
        .collect();
    for c in custom {
        let p = PathBuf::from(&c.exe);
        out.push(DetectedGame {
            id: c.id.clone(),
            name: c.name.clone(),
            installed: p.is_file(),
            custom: true,
            source: Some("manual"),
            install_dir: p.parent().map(|d| d.display().to_string()),
            gpu_preference: read_gpu_pref(&c.exe),
            exe: Some(c.exe.clone()),
            process_names: p.file_name().map(|n| vec![n.to_string_lossy().into_owned()]).unwrap_or_default(),
            configs: Vec::new(),
            reflex: "unknown",
            anti_lag2: "unknown",
            tips: vec!["Eigenes Spiel: Latenzfunktionen bitte im Grafikmenü des Spiels prüfen."],
            last_played_ms: None,
        });
    }
    out.sort_by(|a, b| b.installed.cmp(&a.installed).then(a.name.cmp(&b.name)));
    out
}

pub fn make_custom(name: &str, exe: &str) -> AppResult<CustomGame> {
    let name = name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(AppError::InvalidInput("Name 1–80 Zeichen".into()));
    }
    let p = PathBuf::from(exe.trim());
    if !p.is_file() || !p.extension().map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) {
        return Err(AppError::InvalidInput("Bitte eine existierende .exe-Datei angeben".into()));
    }
    Ok(CustomGame { id: custom_id(name), name: name.into(), exe: p.display().to_string() })
}

/* ── Konfigurations-Backups ─────────────────────────────────────── */

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub id: String,
    pub game_id: String,
    pub created_ms: u64,
    pub note: String,
    /// (Originalpfad, gespeicherter Name)
    pub entries: Vec<(String, String)>,
    pub bytes: u64,
}

const MAX_BACKUP_BYTES: u64 = 300 * 1024 * 1024;

fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<u64> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)?;
        let mut total = 0;
        for e in std::fs::read_dir(src)?.flatten() {
            let ft = e.file_type()?;
            if ft.is_symlink() {
                continue;
            }
            total += copy_recursive(&e.path(), &dst.join(e.file_name()))?;
        }
        Ok(total)
    } else {
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(src, dst)
    }
}

fn game_configs(game: &DetectedGame) -> Vec<PathBuf> {
    game.configs.iter().filter(|c| c.exists).map(|c| PathBuf::from(&c.path)).collect()
}

pub fn backup(root: &Path, game: &DetectedGame, note: &str) -> AppResult<BackupManifest> {
    let configs = game_configs(game);
    if configs.is_empty() {
        return Err(AppError::InvalidInput("Keine Konfigurationsdateien gefunden".into()));
    }
    let total: u64 = game.configs.iter().filter(|c| c.exists).map(|c| c.bytes).sum();
    if total > MAX_BACKUP_BYTES {
        return Err(AppError::InvalidInput("Konfiguration ist größer als 300 MB – Backup abgebrochen".into()));
    }
    let id = format!("{}", now_ms());
    let dir = root.join(&game.id).join(&id);
    std::fs::create_dir_all(&dir)?;
    let mut entries = Vec::new();
    let mut bytes = 0;
    for (i, src) in configs.iter().enumerate() {
        let stored = format!("c{i}");
        bytes += copy_recursive(src, &dir.join(&stored))?;
        entries.push((src.display().to_string(), stored));
    }
    let m = BackupManifest { id, game_id: game.id.clone(), created_ms: now_ms(), note: note.into(), entries, bytes };
    std::fs::write(dir.join("manifest.json"), serde_json::to_vec_pretty(&m)?)?;
    Ok(m)
}

pub fn list_backups(root: &Path, game_id: &str) -> Vec<BackupManifest> {
    let Ok(rd) = std::fs::read_dir(root.join(game_id)) else { return Vec::new() };
    let mut v: Vec<BackupManifest> = rd
        .flatten()
        .filter_map(|e| std::fs::read_to_string(e.path().join("manifest.json")).ok())
        .filter_map(|s| serde_json::from_str(&s).ok())
        .collect();
    v.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
    v
}

pub fn restore(root: &Path, game: &DetectedGame, backup_id: &str) -> AppResult<BackupManifest> {
    if !backup_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::InvalidInput("Ungültige Backup-ID".into()));
    }
    let dir = root.join(&game.id).join(backup_id);
    let m: BackupManifest = serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json"))?)?;
    // Nur bekannte Konfigurationspfade dieses Spiels dürfen überschrieben werden.
    let allowed: Vec<String> = game.configs.iter().map(|c| c.path.clone()).collect();
    for (orig, _) in &m.entries {
        if !allowed.contains(orig) {
            return Err(AppError::InvalidInput(format!("Backup enthält unbekannten Pfad: {orig}")));
        }
    }
    // Aktuellen Stand vorher sichern.
    if !game_configs(game).is_empty() {
        backup(root, game, "Automatisch vor Wiederherstellung")?;
    }
    for (orig, stored) in &m.entries {
        copy_recursive(&dir.join(stored), Path::new(orig))?;
    }
    Ok(m)
}
