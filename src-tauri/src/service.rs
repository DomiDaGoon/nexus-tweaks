//! Höhere Abläufe: Tweaks, Profile/Gaming Mode, Energieschemata, Analyse.

use serde::Serialize;

use crate::error::{lock, AppError, AppResult};
use crate::logic::power::PowerPlan;
use crate::logic::tweaks::{self, evaluate, profile, Target, Tweak, Val, SCHEME_BALANCED, SCHEME_HIGH, SCHEME_ULTIMATE_TEMPLATE};
use crate::platform::{new_id, now_ms, powercfg};
use crate::safety::{ops, BatchReport};
use crate::state::AppState;
use crate::store::ActiveSession;

/* ── Tweaks ──────────────────────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignDto {
    pub target: String,
    pub current: String,
    pub optimized: String,
    pub default: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakDto {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub benefit: &'static str,
    pub description: &'static str,
    pub technical: &'static str,
    pub effect: &'static str,
    pub downsides: &'static str,
    pub activation: &'static str,
    pub needs_admin: bool,
    /// "optimized" | "default" | "custom" | "unknown"
    pub status: &'static str,
    pub error: Option<String>,
    pub assigns: Vec<AssignDto>,
    /// Es gibt eine aktive, von WRATH vorgenommene Änderung → Undo möglich.
    pub undoable: bool,
}

fn tweak_dto(state: &AppState, t: &Tweak) -> TweakDto {
    let mut current = Vec::new();
    let mut error = None;
    for a in &t.assigns {
        match ops::read(&a.target) {
            Ok(v) => current.push(v),
            Err(e) => {
                error = Some(e.to_string());
                break;
            }
        }
    }
    let status = if error.is_some() { "unknown" } else { evaluate(t, &current).as_str() };
    TweakDto {
        id: t.id,
        name: t.name,
        category: t.category.as_str(),
        benefit: t.benefit.as_str(),
        description: t.description,
        technical: t.technical,
        effect: t.effect,
        downsides: t.downsides,
        activation: t.activation.as_str(),
        needs_admin: t.needs_admin(),
        status,
        assigns: t
            .assigns
            .iter()
            .enumerate()
            .map(|(i, a)| AssignDto {
                target: a.target.describe(),
                current: current.get(i).map(Val::display).unwrap_or_else(|| "?".into()),
                optimized: a.optimized.display(),
                default: a.default.display(),
            })
            .collect(),
        error,
        undoable: state.safety.active_for_source(t.id),
    }
}

pub fn list_tweaks(state: &AppState) -> Vec<TweakDto> {
    tweaks::catalog().iter().map(|t| tweak_dto(state, t)).collect()
}

/// Wendet alle Zuweisungen eines Tweaks an. Schlägt eine fehl, werden die
/// bereits angewendeten Zuweisungen dieses Tweaks zurückgerollt.
/// Rückgabe: ob sich etwas geändert hat.
fn apply_assigns(state: &AppState, t: &Tweak, session: &str) -> AppResult<bool> {
    let mut done: Vec<String> = Vec::new();
    for a in &t.assigns {
        match state.safety.apply(session, t.id, t.name, a.target.clone(), a.optimized.clone()) {
            Ok(r) => done.extend(r.change_id),
            Err(e) => {
                for id in done.iter().rev() {
                    let _ = state.safety.undo(id);
                }
                return Err(e);
            }
        }
    }
    Ok(!done.is_empty())
}

pub fn apply_tweak(state: &AppState, id: &str, session: &str) -> AppResult<TweakDto> {
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unknown tweak".into()))?;
    apply_assigns(state, &t, session)?;
    Ok(tweak_dto(state, &t))
}

pub fn undo_tweak(state: &AppState, id: &str) -> AppResult<(TweakDto, BatchReport)> {
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unknown tweak".into()))?;
    let rep = state.safety.undo_source(t.id);
    Ok((tweak_dto(state, &t), rep))
}

/// Setzt einen Tweak auf den Windows-Standard (auch wenn WRATH ihn nicht geändert hat).
pub fn reset_tweak(state: &AppState, id: &str) -> AppResult<TweakDto> {
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unknown tweak".into()))?;
    let session = new_id("reset");
    for a in &t.assigns {
        state.safety.apply(&session, t.id, &format!("{} (default)", t.name), a.target.clone(), a.default.clone())?;
    }
    Ok(tweak_dto(state, &t))
}

/* ── Energieschemata ─────────────────────────────────────────────── */

pub fn set_power_plan(state: &AppState, guid: &str, session: &str) -> AppResult<()> {
    if !powercfg::list()?.iter().any(|p| p.guid == guid) {
        return Err(AppError::InvalidInput("Power plan doesn’t exist".into()));
    }
    state.safety.apply(session, "power-plan", "Switch power plan", Target::ActiveScheme, Val::Sz(guid.into()))?;
    Ok(())
}

/// Liefert die GUID eines Höchstleistungs-Schemas; legt es bei Bedarf an
/// (viele Laptops verstecken es).
pub fn ensure_plan(template: &str) -> AppResult<(String, bool)> {
    let plans = powercfg::list()?;
    if plans.iter().any(|p| p.guid == template) {
        return Ok((template.into(), false));
    }
    Ok((powercfg::duplicate(template)?, true))
}

pub fn add_ultimate() -> AppResult<String> {
    let plans = powercfg::list()?;
    if let Some(p) = plans.iter().find(|p| p.guid == SCHEME_ULTIMATE_TEMPLATE) {
        return Ok(p.guid.clone());
    }
    powercfg::duplicate(SCHEME_ULTIMATE_TEMPLATE)
}

/// Serialisierbare Form eines Energieschemas für das Frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanDto {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

impl From<PowerPlan> for PlanDto {
    fn from(p: PowerPlan) -> Self {
        Self { guid: p.guid, name: p.name, active: p.active }
    }
}

pub fn plans() -> AppResult<Vec<PlanDto>> {
    Ok(powercfg::list()?.into_iter().map(PlanDto::from).collect())
}

/* ── Profile / Gaming Mode ───────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tweaks: Vec<String>,
    pub power_scheme: Option<String>,
    pub changes: Vec<String>,
}

pub fn profiles(state: &AppState) -> Vec<ProfileDto> {
    let cat = tweaks::catalog();
    let label = |id: &str| cat.iter().find(|t| t.id == id).map(|t| t.name.to_string()).unwrap_or_else(|| id.into());
    let mut v: Vec<ProfileDto> = tweaks::PROFILES
        .iter()
        .map(|p| {
            let mut changes: Vec<String> = p.tweaks.iter().map(|t| label(t)).collect();
            if let Some(s) = p.power_scheme {
                changes.insert(0, format!("Power plan: {}", if s == SCHEME_BALANCED { "Balanced" } else { "High performance" }));
            }
            ProfileDto {
                id: p.id.into(),
                name: p.name.into(),
                description: p.description.into(),
                tweaks: p.tweaks.iter().map(|s| s.to_string()).collect(),
                power_scheme: p.power_scheme.map(String::from),
                changes,
            }
        })
        .collect();
    let custom = state.settings().custom_profile;
    v.push(ProfileDto {
        id: "custom".into(),
        name: "Custom Profile".into(),
        description: "Your own selection from the tweak catalogue.".into(),
        changes: custom.iter().map(|t| label(t)).collect(),
        tweaks: custom,
        power_scheme: None,
    });
    v
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileReport {
    pub session_id: String,
    pub applied: Vec<String>,
    pub unchanged: Vec<String>,
    pub failed: Vec<(String, String)>,
    pub notes: Vec<String>,
}

pub fn apply_profile(state: &AppState, profile_id: &str, auto_game: Option<String>) -> AppResult<ProfileReport> {
    let _g = lock(&state.op_lock);
    if state.settings().session.is_some() {
        return Err(AppError::InvalidInput("A gaming mode is already active – please stop it first".into()));
    }
    let (tweak_ids, scheme): (Vec<String>, Option<&str>) = if profile_id == "custom" {
        (state.settings().custom_profile, None)
    } else {
        let p = profile(profile_id).ok_or_else(|| AppError::InvalidInput("Unknown profile".into()))?;
        (p.tweaks.iter().map(|s| s.to_string()).collect(), p.power_scheme)
    };
    if tweak_ids.is_empty() && scheme.is_none() {
        return Err(AppError::InvalidInput("Profile contains no changes".into()));
    }
    let session = new_id("session");
    let mut rep = ProfileReport { session_id: session.clone(), applied: vec![], unchanged: vec![], failed: vec![], notes: vec![] };

    // Energieschema zuerst – Energieoptionen gelten pro Schema.
    if let Some(s) = scheme {
        match ensure_plan(s) {
            Ok((guid, created)) => {
                if created {
                    rep.notes.push("The “High performance” plan was hidden and has been created as a copy.".into());
                }
                match state.safety.apply(&session, "power-plan", "Switch power plan", Target::ActiveScheme, Val::Sz(guid)) {
                    Ok(r) if r.unchanged => rep.unchanged.push("Energieschema".into()),
                    Ok(_) => rep.applied.push("Energieschema".into()),
                    Err(e) => rep.failed.push(("Energieschema".into(), e.to_string())),
                }
            }
            Err(e) => rep.failed.push(("Energieschema".into(), e.to_string())),
        }
    }

    let auto = auto_game.is_some();
    for id in &tweak_ids {
        let Some(t) = tweaks::find(id) else { continue };
        if auto && t.needs_admin() {
            rep.notes.push(format!("“{}” skipped: needs admin rights (not possible in auto mode).", t.name));
            continue;
        }
        match apply_assigns(state, &t, &session) {
            Ok(true) => rep.applied.push(t.name.into()),
            Ok(false) => rep.unchanged.push(t.name.into()),
            Err(e) => rep.failed.push((t.name.into(), e.to_string())),
        }
    }

    state.update_settings(|s| {
        s.session = Some(ActiveSession { session_id: session.clone(), profile_id: profile_id.into(), started_ms: now_ms(), auto, game: auto_game });
    })?;
    Ok(rep)
}

pub fn stop_session(state: &AppState) -> AppResult<BatchReport> {
    let _g = lock(&state.op_lock);
    let Some(s) = state.settings().session else {
        return Err(AppError::InvalidInput("No gaming mode active".into()));
    };
    let rep = state.safety.undo_session(&s.session_id);
    state.update_settings(|st| st.session = None)?;
    Ok(rep)
}

/* ── OPTIMIZE MY PC: Analyse ─────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub id: String,
    /// "high" | "medium" | "low" | "info"
    pub priority: &'static str,
    /// "performance" | "stability" | "comfort" | "config" | "not_recommended"
    pub kind: &'static str,
    pub title: String,
    pub description: String,
    pub reason: String,
    pub expected: String,
    pub downside: String,
    pub difficulty: &'static str,
    pub reversible: bool,
    /// Ausführbare Aktion: "tweak:<id>", "plan:high", "navigate:<modul>" oder None.
    pub action: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub steps: Vec<(String, String)>,
    pub recommendations: Vec<Recommendation>,
}

pub fn analyze(state: &AppState) -> Analysis {
    let mut steps = Vec::new();
    let mut recs = Vec::new();

    // 1–2: System & Hardware
    let info = crate::hardware::collect();
    steps.push(("Hardware detected".into(), format!("{} · {} GPU(s) · {:.0} GB RAM", info.cpu.model.clone().unwrap_or_default(), info.gpus.len(), info.memory.total_bytes as f64 / 1073741824.0)));

    // 3: Windows-/Gaming-Konfiguration
    let tweaks = list_tweaks(state);
    let gaming = profile("gaming").map(|p| p.tweaks).unwrap_or(&[]);
    let mut open = 0;
    for t in tweaks.iter().filter(|t| gaming.contains(&t.id) && t.status != "optimized" && t.status != "unknown") {
        open += 1;
        let priority = match t.id {
            "game_dvr_off" | "game_mode" => "high",
            "mouse_accel_off" | "usb_suspend_off" => "medium",
            _ => "low",
        };
        recs.push(Recommendation {
            id: format!("tweak:{}", t.id),
            priority,
            kind: t.benefit,
            title: t.name.into(),
            description: t.description.into(),
            reason: format!("Current state: {}", if t.status == "default" { "Windows default" } else { "abweichend" }),
            expected: t.effect.into(),
            downside: t.downsides.into(),
            difficulty: "einfach",
            reversible: true,
            action: Some(format!("tweak:{}", t.id)),
        });
    }
    steps.push(("Windows & gaming settings checked".into(), format!("{} of {} recommended settings open", open, gaming.len())));

    // Energie
    match (powercfg::active(), powercfg::list()) {
        (Ok(active), Ok(plans)) => {
            let name = plans.iter().find(|p| p.guid == active).map(|p| p.name.clone()).unwrap_or_default();
            steps.push(("Power plan checked".into(), name.clone()));
            if active == "a1841308-3541-4fab-bc81-f71556f20b4a" {
                recs.push(Recommendation {
                    id: "plan:high".into(), priority: "high", kind: "performance",
                    title: "Power saver is active".into(),
                    description: "Switch to “High performance”.".into(),
                    reason: "Power saver clearly limits CPU clock and performance.".into(),
                    expected: "Noticeably higher CPU performance in games.".into(),
                    downside: "Higher power draw; shorter battery life on laptops.".into(),
                    difficulty: "einfach", reversible: true, action: Some("plan:high".into()),
                });
            } else if active != SCHEME_HIGH && !name.to_lowercase().contains("ultimat") && !name.to_lowercase().contains("leistung") {
                recs.push(Recommendation {
                    id: "plan:high".into(), priority: "medium", kind: "performance",
                    title: "Use the “High performance” power plan".into(),
                    description: format!("Current: {name}."),
                    reason: "“High performance” keeps the CPU and devices in faster states and reacts faster to load spikes.".into(),
                    expected: "More even frame times, especially in CPU-heavy games. Often only a small effect on modern desktop CPUs.".into(),
                    downside: "Higher idle power draw; shorter battery life on laptops.".into(),
                    difficulty: "einfach", reversible: true, action: Some("plan:high".into()),
                });
            }
        }
        _ => steps.push(("Energieschema".into(), "can’t be read".into())),
    }

    // 5: Hintergrundlast
    let _ = crate::monitoring::processes(&state.monitor);
    std::thread::sleep(std::time::Duration::from_millis(800));
    let procs = crate::monitoring::processes(&state.monitor);
    let heavy: Vec<_> = procs.iter().filter(|p| p.cpu >= 8.0 && p.class == "normal").take(5).collect();
    let overlays: Vec<_> = procs.iter().filter_map(|p| p.overlay).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    steps.push(("Background load analysed".into(), format!("{} processes, {} with high CPU load", procs.len(), heavy.len())));
    if !heavy.is_empty() {
        recs.push(Recommendation {
            id: "procs".into(), priority: "medium", kind: "performance",
            title: "Processes with high background load".into(),
            description: heavy.iter().map(|p| format!("{} ({:.0} %)", p.name, p.cpu)).collect::<Vec<_>>().join(", "),
            reason: "These processes are using noticeable CPU time right now.".into(),
            expected: "More CPU headroom for games if they are closed before playing.".into(),
            downside: "Only close what you don’t need right now.".into(),
            difficulty: "einfach", reversible: true, action: Some("navigate:process".into()),
        });
    }
    if !overlays.is_empty() {
        recs.push(Recommendation {
            id: "overlays".into(), priority: "low", kind: "performance",
            title: "Active overlays/recording tools".into(),
            description: overlays.join(", "),
            reason: "Overlays hook into the graphics output and can worsen frame times or clash with anti-cheat.".into(),
            expected: "From no effect to noticeable depending on the tool – best checked with a benchmark.".into(),
            downside: "Overlay features (chat, recording) are lost.".into(),
            difficulty: "mittel", reversible: true, action: Some("navigate:gaming".into()),
        });
    }

    // Autostart
    if let Ok(st) = crate::startup::list() {
        let enabled = st.iter().filter(|e| e.enabled).count();
        steps.push(("Autostart checked".into(), format!("{enabled} active entries")));
        if enabled > 8 {
            recs.push(Recommendation {
                id: "startup".into(), priority: "low", kind: "comfort",
                title: format!("{enabled} startup programs"),
                description: "Many programs start with Windows and keep running in the background.".into(),
                reason: "Every startup program lengthens boot time and uses RAM.".into(),
                expected: "Faster boot, less background load.".into(),
                downside: "Disabled programs must be started manually when needed.".into(),
                difficulty: "einfach", reversible: true, action: Some("navigate:windows".into()),
            });
        }
    }

    // Speicher
    if let Some(sysd) = info.disks.iter().find(|d| d.mount_point.to_uppercase().starts_with("C:")) {
        let free = sysd.available_bytes as f64 / sysd.total_bytes.max(1) as f64 * 100.0;
        steps.push(("Storage checked".into(), format!("C: {free:.0} % frei")));
        if free < 15.0 {
            recs.push(Recommendation {
                id: "disk".into(), priority: if free < 8.0 { "high" } else { "medium" }, kind: "stability",
                title: format!("System drive almost full ({free:.0} % free)"),
                description: "Little free space slows down updates, the page file and shader caches.".into(),
                reason: "Windows and games need free space for caches and updates.".into(),
                expected: "More reliable updates, less streaming stutter.".into(),
                downside: "Keine.".into(),
                difficulty: "einfach", reversible: false, action: Some("navigate:cleaner".into()),
            });
        }
    }
    if info.memory.total_bytes < 15 * 1024 * 1024 * 1024 {
        recs.push(Recommendation {
            id: "ram".into(), priority: "info", kind: "config",
            title: "Less than 16 GB RAM".into(),
            description: "Many current games recommend 16 GB.".into(),
            reason: "When RAM is full, Windows pages to disk – that causes stutter.".into(),
            expected: "A RAM upgrade is the most effective measure here; software tweaks can’t replace it.".into(),
            downside: "Kosten.".into(),
            difficulty: "mittel", reversible: false, action: None,
        });
    }

    // Treiber
    for g in &info.gpus {
        if let Some(date) = &g.driver_date {
            let year: i32 = date.get(0..4).and_then(|y| y.parse().ok()).unwrap_or(0);
            let now_year = 1970 + (now_ms() / 1000 / 31_557_600) as i32;
            if year > 0 && now_year - year >= 1 && g.vendor != "other" {
                recs.push(Recommendation {
                    id: format!("driver:{}", g.vendor), priority: "medium", kind: "stability",
                    title: format!("Graphics driver from {date}"),
                    description: format!("{} – driver {}", g.name.clone().unwrap_or_default(), g.driver_version.clone().unwrap_or_default()),
                    reason: "New drivers contain game optimisations and bug fixes.".into(),
                    expected: "Better compatibility and sometimes more performance in new games.".into(),
                    downside: "New drivers can rarely bring new problems. Only install from the manufacturer’s official site.".into(),
                    difficulty: "mittel", reversible: true, action: Some("navigate:hardware".into()),
                });
            }
        }
    }
    steps.push(("Driver checked".into(), format!("{} graphics adapter", info.gpus.len())));

    // Ausdrücklich nicht empfohlen
    recs.push(Recommendation {
        id: "no-defender".into(), priority: "info", kind: "not_recommended",
        title: "Disable Windows Defender / firewall".into(),
        description: "Often recommended in “FPS boost” guides.".into(),
        reason: "No measurable FPS gain while gaming, but a big security risk. WRATH deliberately doesn’t offer it.".into(),
        expected: "No benefit.".into(),
        downside: "Protection against malware is lost.".into(),
        difficulty: "einfach", reversible: true, action: None,
    });
    recs.push(Recommendation {
        id: "no-tcp".into(), priority: "info", kind: "not_recommended",
        title: "TCP/Nagle “ping tweaks” in the registry".into(),
        description: "TcpAckFrequency, TCPNoDelay, NetworkThrottlingIndex etc.".into(),
        reason: "Modern games use UDP or set socket options themselves; these keys have no proven effect on game ping on current Windows.".into(),
        expected: "No measurable benefit.".into(),
        downside: "Can make other network applications worse.".into(),
        difficulty: "mittel", reversible: true, action: None,
    });

    recs.push(Recommendation {
        id: "no-sysresp".into(), priority: "info", kind: "not_recommended",
        title: "“SystemResponsiveness = 0” and MMCSS game priorities".into(),
        description: "Popular registry values under …\\Multimedia\\SystemProfile.".into(),
        reason: "Microsoft documents that values below 10 are clamped to 20 – a 0 does nothing. MMCSS only affects threads that register with it (mainly audio); most games don’t.".into(),
        expected: "No measurable benefit.".into(),
        downside: "Wrong values can break audio/MIDI apps.".into(),
        difficulty: "mittel", reversible: true, action: None,
    });
    recs.push(Recommendation {
        id: "no-prio-sep".into(), priority: "info", kind: "not_recommended",
        title: "Win32PrioritySeparation “FPS values”".into(),
        description: "Changes how CPU time slices are split between foreground and background.".into(),
        reason: "The Windows client default already gives the foreground app short, variable time slices with the maximum boost – the same as “Adjust for best performance of: Programs”. Other values have no proven FPS gain.".into(),
        expected: "No measurable benefit.".into(),
        downside: "Background tasks (voice chat, streaming) can get too little CPU time.".into(),
        difficulty: "mittel", reversible: true, action: None,
    });

    let order = |p: &str| match p {
        "high" => 0,
        "medium" => 1,
        "low" => 2,
        _ => 3,
    };
    recs.sort_by_key(|r| order(r.priority));
    Analysis { steps, recommendations: recs }
}

/// Wendet die ausgewählten Empfehlungen in einer Sitzung an.
pub fn apply_recommendations(state: &AppState, actions: &[String]) -> AppResult<ProfileReport> {
    let _g = lock(&state.op_lock);
    let session = new_id("optimize");
    let mut rep = ProfileReport { session_id: session.clone(), applied: vec![], unchanged: vec![], failed: vec![], notes: vec![] };
    // Energieschema zuerst.
    let mut sorted: Vec<&String> = actions.iter().collect();
    sorted.sort_by_key(|a| !a.starts_with("plan:"));
    for a in sorted {
        if a == "plan:high" {
            match ensure_plan(SCHEME_HIGH).and_then(|(g, _)| set_power_plan(state, &g, &session)) {
                Ok(()) => rep.applied.push("High performance power plan".into()),
                Err(e) => rep.failed.push(("Energieschema".into(), e.to_string())),
            }
        } else if let Some(id) = a.strip_prefix("tweak:") {
            match apply_tweak(state, id, &session) {
                Ok(t) => rep.applied.push(t.name.into()),
                Err(e) => rep.failed.push((id.into(), e.to_string())),
            }
        } else {
            return Err(AppError::InvalidInput(format!("Unknown action {a}")));
        }
    }
    Ok(rep)
}
