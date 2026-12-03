//! Cleaner & Speicheranalyse.
//!
//! Sicherheitsregeln:
//! - Gelöscht werden ausschließlich Dateien aus einem vorherigen Scan.
//! - Jede Datei muss (kanonisch) innerhalb ihres Kategorie-Wurzelordners liegen.
//! - Temporäre Dateien erst ab 24 h Alter (laufende Installer bleiben unberührt).
//! - Keine persönlichen Dateien, keine Browserdaten, keine Passwörter/Cookies.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;

use crate::error::{lock, AppError, AppResult};
use crate::platform::{env_path, new_id};

struct CatDef {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    downside: &'static str,
    roots: &'static [(&'static str, &'static str)],
    min_age_hours: u64,
}

const CATEGORIES: &[CatDef] = &[
    CatDef {
        id: "user_temp", name: "Temporäre Dateien (Benutzer)",
        description: "Reste von Installationen und Programmen im Benutzer-Temp-Ordner.",
        downside: "Keine – nur Dateien älter als 24 Stunden.",
        roots: &[("TEMP", "")], min_age_hours: 24,
    },
    CatDef {
        id: "windows_temp", name: "Temporäre Dateien (Windows)",
        description: "Windows-Temp-Ordner. Ohne Adminrechte sind viele Dateien nicht lesbar und werden übersprungen.",
        downside: "Keine – nur Dateien älter als 24 Stunden.",
        roots: &[("SystemRoot", "Temp")], min_age_hours: 24,
    },
    CatDef {
        id: "dx_shader", name: "DirectX-Shader-Cache",
        description: "Von Windows zwischengespeicherte, kompilierte Shader.",
        downside: "Spiele kompilieren Shader neu – die ersten Starts können kurz ruckeln. Sinnvoll nach Treiberupdates oder bei Grafikfehlern.",
        roots: &[("LOCALAPPDATA", "D3DSCache")], min_age_hours: 0,
    },
    CatDef {
        id: "nvidia_shader", name: "NVIDIA-Shader-Cache",
        description: "DirectX- und OpenGL-Shader-Cache des NVIDIA-Treibers.",
        downside: "Shader werden neu kompiliert – erste Spielstarts können kurz ruckeln.",
        roots: &[("LOCALAPPDATA", r"NVIDIA\DXCache"), ("LOCALAPPDATA", r"NVIDIA\GLCache")], min_age_hours: 0,
    },
    CatDef {
        id: "amd_shader", name: "AMD-Shader-Cache",
        description: "DirectX- und Vulkan-Shader-Cache des AMD-Treibers.",
        downside: "Shader werden neu kompiliert – erste Spielstarts können kurz ruckeln.",
        roots: &[("LOCALAPPDATA", r"AMD\DxCache"), ("LOCALAPPDATA", r"AMD\DxcCache"), ("LOCALAPPDATA", r"AMD\VkCache")], min_age_hours: 0,
    },
    CatDef {
        id: "crash_dumps", name: "Absturzabbilder",
        description: "Speicherabbilder abgestürzter Programme.",
        downside: "Für Fehleranalysen durch Entwickler nicht mehr verfügbar.",
        roots: &[("LOCALAPPDATA", "CrashDumps")], min_age_hours: 0,
    },
    CatDef {
        id: "wer", name: "Windows-Fehlerberichte",
        description: "Archivierte und wartende Fehlerberichte.",
        downside: "Ältere Fehlerberichte sind danach nicht mehr einsehbar.",
        roots: &[("LOCALAPPDATA", r"Microsoft\Windows\WER"), ("ProgramData", r"Microsoft\Windows\WER\ReportArchive")], min_age_hours: 0,
    },
];

const MAX_PREVIEW: usize = 300;

/// Entfernt das `\\?\`-Präfix kanonischer Windows-Pfade für die Anzeige.
pub fn disp(p: &Path) -> String {
    let s = p.display().to_string();
    s.strip_prefix(r"\\?\").map(String::from).unwrap_or(s)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryResult {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub downside: &'static str,
    pub roots: Vec<String>,
    pub file_count: usize,
    pub total_bytes: u64,
    /// Die größten Dateien (max. 300) zur Vorschau. Die vollständige Liste liegt im Backend.
    pub preview: Vec<FileEntry>,
    pub skipped: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub scan_id: String,
    pub categories: Vec<CategoryResult>,
    pub total_bytes: u64,
}

struct StoredScan {
    created: Instant,
    files: HashMap<&'static str, (Vec<PathBuf>, Vec<PathBuf>)>, // (Dateien, kanonische Wurzeln)
}

#[derive(Default)]
pub struct CleanerState {
    scans: Mutex<HashMap<String, StoredScan>>,
}

fn walk(root: &Path, min_age: Duration, out: &mut Vec<(PathBuf, u64)>, skipped: &mut usize) {
    let Ok(rd) = std::fs::read_dir(root) else {
        *skipped += 1;
        return;
    };
    let now = SystemTime::now();
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue; // Verknüpfungen/Junctions nie verfolgen
        }
        let p = e.path();
        if ft.is_dir() {
            walk(&p, min_age, out, skipped);
        } else if ft.is_file() {
            let Ok(md) = e.metadata() else {
                *skipped += 1;
                continue;
            };
            let old_enough = min_age.is_zero()
                || md.modified().ok().and_then(|m| now.duration_since(m).ok()).map(|a| a >= min_age).unwrap_or(false);
            if old_enough {
                out.push((p, md.len()));
            }
        }
    }
}

pub fn scan(state: &CleanerState) -> AppResult<ScanResult> {
    let mut results = Vec::new();
    let mut stored = HashMap::new();
    let mut total = 0;
    for c in CATEGORIES {
        let mut files = Vec::new();
        let mut skipped = 0;
        let mut roots = Vec::new();
        for (env, rel) in c.roots {
            let Some(base) = env_path(env) else { continue };
            let root = if rel.is_empty() { base } else { base.join(rel) };
            let Ok(canon) = root.canonicalize() else { continue };
            walk(&canon, Duration::from_secs(c.min_age_hours * 3600), &mut files, &mut skipped);
            roots.push(canon);
        }
        files.sort_by(|a, b| b.1.cmp(&a.1));
        let bytes: u64 = files.iter().map(|f| f.1).sum();
        total += bytes;
        results.push(CategoryResult {
            id: c.id,
            name: c.name,
            description: c.description,
            downside: c.downside,
            roots: roots.iter().map(|r| disp(r)).collect(),
            file_count: files.len(),
            total_bytes: bytes,
            preview: files.iter().take(MAX_PREVIEW).map(|(p, b)| FileEntry { path: disp(p), bytes: *b }).collect(),
            skipped,
        });
        stored.insert(c.id, (files.into_iter().map(|f| f.0).collect(), roots));
    }
    let id = new_id("scan");
    let mut scans = lock(&state.scans);
    scans.retain(|_, s| s.created.elapsed() < Duration::from_secs(3600));
    scans.insert(id.clone(), StoredScan { created: Instant::now(), files: stored });
    Ok(ScanResult { scan_id: id, categories: results, total_bytes: total })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub deleted_files: usize,
    pub freed_bytes: u64,
    pub failed: usize,
}

pub fn clean(state: &CleanerState, scan_id: &str, categories: &[String]) -> AppResult<CleanResult> {
    let scan = lock(&state.scans)
        .remove(scan_id)
        .ok_or_else(|| AppError::InvalidInput("Scan ist abgelaufen – bitte erneut scannen".into()))?;
    let mut res = CleanResult { deleted_files: 0, freed_bytes: 0, failed: 0 };
    for cat in categories {
        let Some((files, roots)) = scan.files.iter().find(|(k, _)| **k == cat.as_str()).map(|(_, v)| v) else {
            return Err(AppError::InvalidInput(format!("Unbekannte Kategorie {cat}")));
        };
        for f in files {
            // Erneut kanonisieren: Datei muss noch existieren und im Wurzelordner liegen.
            let Ok(c) = f.canonicalize() else { continue };
            if !roots.iter().any(|r| c.starts_with(r)) {
                res.failed += 1;
                continue;
            }
            let len = std::fs::metadata(&c).map(|m| m.len()).unwrap_or(0);
            match std::fs::remove_file(&c) {
                Ok(()) => {
                    res.deleted_files += 1;
                    res.freed_bytes += len;
                }
                Err(_) => res.failed += 1, // gesperrt/in Benutzung
            }
        }
        for r in roots {
            remove_empty_dirs(r, true);
        }
    }
    Ok(res)
}

fn remove_empty_dirs(dir: &Path, is_root: bool) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir() && !t.is_symlink()).unwrap_or(false) {
                remove_empty_dirs(&e.path(), false);
            }
        }
    }
    if !is_root {
        let _ = std::fs::remove_dir(dir); // schlägt fehl, wenn nicht leer – gewollt
    }
}

/* ── Große Dateien ──────────────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LargeFiles {
    pub root: String,
    pub files: Vec<FileEntry>,
    pub scanned_files: usize,
    pub truncated: bool,
}

pub fn large_files(min_mb: u64) -> AppResult<LargeFiles> {
    if !(50..=100_000).contains(&min_mb) {
        return Err(AppError::InvalidInput("Mindestgröße 50 MB – 100 GB".into()));
    }
    let root = env_path("USERPROFILE").ok_or_else(|| AppError::System("Benutzerordner unbekannt".into()))?;
    let deadline = Instant::now() + Duration::from_secs(25);
    let min = min_mb * 1024 * 1024;
    let mut found = Vec::new();
    let mut count = 0usize;
    let mut stack = vec![root.clone()];
    let mut truncated = false;
    while let Some(dir) = stack.pop() {
        if Instant::now() > deadline {
            truncated = true;
            break;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                stack.push(e.path());
            } else if ft.is_file() {
                count += 1;
                if let Ok(md) = e.metadata() {
                    if md.len() >= min {
                        found.push(FileEntry { path: e.path().display().to_string(), bytes: md.len() });
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    found.truncate(100);
    Ok(LargeFiles { root: root.display().to_string(), files: found, scanned_files: count, truncated })
}
