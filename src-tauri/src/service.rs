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
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unbekannter Tweak".into()))?;
    apply_assigns(state, &t, session)?;
    Ok(tweak_dto(state, &t))
}

pub fn undo_tweak(state: &AppState, id: &str) -> AppResult<(TweakDto, BatchReport)> {
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unbekannter Tweak".into()))?;
    let rep = state.safety.undo_source(t.id);
    Ok((tweak_dto(state, &t), rep))
}

/// Setzt einen Tweak auf den Windows-Standard (auch wenn WRATH ihn nicht geändert hat).
pub fn reset_tweak(state: &AppState, id: &str) -> AppResult<TweakDto> {
    let t = tweaks::find(id).ok_or_else(|| AppError::InvalidInput("Unbekannter Tweak".into()))?;
    let session = new_id("reset");
    for a in &t.assigns {
        state.safety.apply(&session, t.id, &format!("{} (Standard)", t.name), a.target.clone(), a.default.clone())?;
    }
    Ok(tweak_dto(state, &t))
}

/* ── Energieschemata ─────────────────────────────────────────────── */

pub fn set_power_plan(state: &AppState, guid: &str, session: &str) -> AppResult<()> {
    if !powercfg::list()?.iter().any(|p| p.guid == guid) {
        return Err(AppError::InvalidInput("Energieschema existiert nicht".into()));
    }
    state.safety.apply(session, "power-plan", "Energieschema wechseln", Target::ActiveScheme, Val::Sz(guid.into()))?;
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
                changes.insert(0, format!("Energieschema: {}", if s == SCHEME_BALANCED { "Ausbalanciert" } else { "Höchstleistung" }));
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
        description: "Deine eigene Auswahl aus dem Tweak-Katalog.".into(),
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
        return Err(AppError::InvalidInput("Es ist bereits ein Gaming-Modus aktiv – bitte zuerst beenden".into()));
    }
    let (tweak_ids, scheme): (Vec<String>, Option<&str>) = if profile_id == "custom" {
        (state.settings().custom_profile, None)
    } else {
        let p = profile(profile_id).ok_or_else(|| AppError::InvalidInput("Unbekanntes Profil".into()))?;
        (p.tweaks.iter().map(|s| s.to_string()).collect(), p.power_scheme)
    };
    if tweak_ids.is_empty() && scheme.is_none() {
        return Err(AppError::InvalidInput("Profil enthält keine Änderungen".into()));
    }
    let session = new_id("session");
    let mut rep = ProfileReport { session_id: session.clone(), applied: vec![], unchanged: vec![], failed: vec![], notes: vec![] };

    // Energieschema zuerst – Energieoptionen gelten pro Schema.
    if let Some(s) = scheme {
        match ensure_plan(s) {
            Ok((guid, created)) => {
                if created {
                    rep.notes.push("Das Schema „Höchstleistung“ war ausgeblendet und wurde als Kopie angelegt.".into());
                }
                match state.safety.apply(&session, "power-plan", "Energieschema wechseln", Target::ActiveScheme, Val::Sz(guid)) {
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
            rep.notes.push(format!("„{}“ übersprungen: benötigt Adminrechte (im Auto-Modus nicht möglich).", t.name));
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
        return Err(AppError::InvalidInput("Kein Gaming-Modus aktiv".into()));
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
    steps.push(("Hardware erkannt".into(), format!("{} · {} GPU(s) · {:.0} GB RAM", info.cpu.model.clone().unwrap_or_default(), info.gpus.len(), info.memory.total_bytes as f64 / 1073741824.0)));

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
            reason: format!("Aktueller Zustand: {}", if t.status == "default" { "Windows-Standard" } else { "abweichend" }),
            expected: t.effect.into(),
            downside: t.downsides.into(),
            difficulty: "einfach",
            reversible: true,
            action: Some(format!("tweak:{}", t.id)),
        });
    }
    steps.push(("Windows- & Gaming-Einstellungen geprüft".into(), format!("{} von {} empfohlenen Einstellungen offen", open, gaming.len())));

    // Energie
    match (powercfg::active(), powercfg::list()) {
        (Ok(active), Ok(plans)) => {
            let name = plans.iter().find(|p| p.guid == active).map(|p| p.name.clone()).unwrap_or_default();
            steps.push(("Energieschema geprüft".into(), name.clone()));
            if active == "a1841308-3541-4fab-bc81-f71556f20b4a" {
                recs.push(Recommendation {
                    id: "plan:high".into(), priority: "high", kind: "performance",
                    title: "Energiesparmodus ist aktiv".into(),
                    description: "Wechsel auf „Höchstleistung“.".into(),
                    reason: "Der Energiesparmodus begrenzt CPU-Takt und Leistung deutlich.".into(),
                    expected: "Spürbar höhere CPU-Leistung in Spielen.".into(),
                    downside: "Höherer Stromverbrauch; auf Laptops kürzere Akkulaufzeit.".into(),
                    difficulty: "einfach", reversible: true, action: Some("plan:high".into()),
                });
            } else if active != SCHEME_HIGH && !name.to_lowercase().contains("ultimat") && !name.to_lowercase().contains("leistung") {
                recs.push(Recommendation {
                    id: "plan:high".into(), priority: "medium", kind: "performance",
                    title: "Energieschema „Höchstleistung“ verwenden".into(),
                    description: format!("Aktuell: {name}."),
                    reason: "„Höchstleistung“ hält CPU und Geräte in schnelleren Zuständen und reagiert schneller auf Lastspitzen.".into(),
                    expected: "Gleichmäßigere Frametimes, v. a. bei CPU-lastigen Spielen. Auf modernen Desktop-CPUs oft nur kleiner Effekt.".into(),
                    downside: "Höherer Leerlaufverbrauch; auf Laptops kürzere Akkulaufzeit.".into(),
                    difficulty: "einfach", reversible: true, action: Some("plan:high".into()),
                });
            }
        }
        _ => steps.push(("Energieschema".into(), "nicht lesbar".into())),
    }

    // 5: Hintergrundlast
    let _ = crate::monitoring::processes(&state.monitor);
    std::thread::sleep(std::time::Duration::from_millis(800));
    let procs = crate::monitoring::processes(&state.monitor);
    let heavy: Vec<_> = procs.iter().filter(|p| p.cpu >= 8.0 && p.class == "normal").take(5).collect();
    let overlays: Vec<_> = procs.iter().filter_map(|p| p.overlay).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    steps.push(("Hintergrundlast analysiert".into(), format!("{} Prozesse, {} mit hoher CPU-Last", procs.len(), heavy.len())));
    if !heavy.is_empty() {
        recs.push(Recommendation {
            id: "procs".into(), priority: "medium", kind: "performance",
            title: "Prozesse mit hoher Hintergrundlast".into(),
            description: heavy.iter().map(|p| format!("{} ({:.0} %)", p.name, p.cpu)).collect::<Vec<_>>().join(", "),
            reason: "Diese Prozesse belegen gerade spürbar CPU-Zeit.".into(),
            expected: "Mehr CPU-Reserve für Spiele, wenn sie vor dem Spielen geschlossen werden.".into(),
            downside: "Nur schließen, was du gerade nicht brauchst.".into(),
            difficulty: "einfach", reversible: true, action: Some("navigate:process".into()),
        });
    }
    if !overlays.is_empty() {
        recs.push(Recommendation {
            id: "overlays".into(), priority: "low", kind: "performance",
            title: "Aktive Overlays/Aufnahme-Tools".into(),
            description: overlays.join(", "),
            reason: "Overlays haken sich in die Grafikausgabe ein und können Frametimes verschlechtern oder mit Anti-Cheat kollidieren.".into(),
            expected: "Je nach Tool kein bis spürbarer Effekt – am besten per Benchmark prüfen.".into(),
            downside: "Overlay-Funktionen (Chat, Aufnahme) entfallen.".into(),
            difficulty: "mittel", reversible: true, action: Some("navigate:gaming".into()),
        });
    }

    // Autostart
    if let Ok(st) = crate::startup::list() {
        let enabled = st.iter().filter(|e| e.enabled).count();
        steps.push(("Autostart geprüft".into(), format!("{enabled} aktive Einträge")));
        if enabled > 8 {
            recs.push(Recommendation {
                id: "startup".into(), priority: "low", kind: "comfort",
                title: format!("{enabled} Autostart-Programme"),
                description: "Viele Programme starten mit Windows und laufen dauerhaft im Hintergrund.".into(),
                reason: "Jedes Autostart-Programm verlängert den Start und belegt RAM.".into(),
                expected: "Schnellerer Systemstart, weniger Hintergrundlast.".into(),
                downside: "Deaktivierte Programme müssen bei Bedarf manuell gestartet werden.".into(),
                difficulty: "einfach", reversible: true, action: Some("navigate:windows".into()),
            });
        }
    }

    // Speicher
    if let Some(sysd) = info.disks.iter().find(|d| d.mount_point.to_uppercase().starts_with("C:")) {
        let free = sysd.available_bytes as f64 / sysd.total_bytes.max(1) as f64 * 100.0;
        steps.push(("Speicherplatz geprüft".into(), format!("C: {free:.0} % frei")));
        if free < 15.0 {
            recs.push(Recommendation {
                id: "disk".into(), priority: if free < 8.0 { "high" } else { "medium" }, kind: "stability",
                title: format!("Systemlaufwerk fast voll ({free:.0} % frei)"),
                description: "Wenig freier Platz verlangsamt Updates, Auslagerungsdatei und Shader-Caches.".into(),
                reason: "Windows und Spiele brauchen freien Platz für Caches und Updates.".into(),
                expected: "Stabilere Updates, weniger Nachladeruckler.".into(),
                downside: "Keine.".into(),
                difficulty: "einfach", reversible: false, action: Some("navigate:cleaner".into()),
            });
        }
    }
    if info.memory.total_bytes < 15 * 1024 * 1024 * 1024 {
        recs.push(Recommendation {
            id: "ram".into(), priority: "info", kind: "config",
            title: "Weniger als 16 GB RAM".into(),
            description: "Viele aktuelle Spiele empfehlen 16 GB.".into(),
            reason: "Bei vollem RAM lagert Windows auf den Datenträger aus – das verursacht Ruckler.".into(),
            expected: "Ein RAM-Upgrade ist hier die wirksamste Maßnahme; Software-Tweaks können das nicht ersetzen.".into(),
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
                    title: format!("Grafiktreiber vom {date}"),
                    description: format!("{} – Treiber {}", g.name.clone().unwrap_or_default(), g.driver_version.clone().unwrap_or_default()),
                    reason: "Neue Treiber enthalten Spieleoptimierungen und Fehlerbehebungen.".into(),
                    expected: "Bessere Kompatibilität und teils mehr Leistung in neuen Spielen.".into(),
                    downside: "Neue Treiber können selten neue Probleme bringen. Nur von der offiziellen Herstellerseite installieren.".into(),
                    difficulty: "mittel", reversible: true, action: Some("navigate:hardware".into()),
                });
            }
        }
    }
    steps.push(("Treiber geprüft".into(), format!("{} Grafikadapter", info.gpus.len())));

    // Ausdrücklich nicht empfohlen
    recs.push(Recommendation {
        id: "no-defender".into(), priority: "info", kind: "not_recommended",
        title: "Windows Defender / Firewall deaktivieren".into(),
        description: "Wird oft in „FPS-Boost“-Anleitungen empfohlen.".into(),
        reason: "Im Spielbetrieb kein messbarer FPS-Gewinn, aber großes Sicherheitsrisiko. WRATH bietet das bewusst nicht an.".into(),
        expected: "Kein Nutzen.".into(),
        downside: "Schutz vor Schadsoftware entfällt.".into(),
        difficulty: "einfach", reversible: true, action: None,
    });
    recs.push(Recommendation {
        id: "no-tcp".into(), priority: "info", kind: "not_recommended",
        title: "TCP-/Nagle-„Ping-Tweaks“ in der Registry".into(),
        description: "TcpAckFrequency, TCPNoDelay, NetworkThrottlingIndex usw.".into(),
        reason: "Moderne Spiele nutzen UDP oder setzen Socket-Optionen selbst; diese Schlüssel haben auf aktuellem Windows keinen belegbaren Effekt auf den Spiel-Ping.".into(),
        expected: "Kein messbarer Nutzen.".into(),
        downside: "Kann andere Netzwerkanwendungen verschlechtern.".into(),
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
                Ok(()) => rep.applied.push("Energieschema Höchstleistung".into()),
                Err(e) => rep.failed.push(("Energieschema".into(), e.to_string())),
            }
        } else if let Some(id) = a.strip_prefix("tweak:") {
            match apply_tweak(state, id, &session) {
                Ok(t) => rep.applied.push(t.name.into()),
                Err(e) => rep.failed.push((id.into(), e.to_string())),
            }
        } else {
            return Err(AppError::InvalidInput(format!("Unbekannte Aktion {a}")));
        }
    }
    Ok(rep)
}
