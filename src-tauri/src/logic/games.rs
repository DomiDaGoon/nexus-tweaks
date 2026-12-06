//! Spielekatalog: Erkennungsmerkmale, Konfigurationsdateien und Hinweise.
//! WRATH liest und sichert nur Konfigurationsdateien – Spieldateien,
//! Anti-Cheat-Komponenten und Spielmechaniken werden nie verändert.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Install,
    LocalAppData,
    RoamingAppData,
    Documents,
    UserProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Yes,
    No,
    Unknown,
}

impl Support {
    pub fn as_str(self) -> &'static str {
        match self {
            Support::Yes => "yes",
            Support::No => "no",
            Support::Unknown => "unknown",
        }
    }
}

pub struct GameDef {
    pub id: &'static str,
    pub name: &'static str,
    pub steam_appids: &'static [u32],
    /// Teilstrings von Epic `AppName`/`DisplayName` (klein geschrieben).
    pub epic_match: &'static [&'static str],
    /// Riot-Produkt-ID (Metadata-Ordner).
    pub riot_product: Option<&'static str>,
    /// Fallback-Installationspfade (Umgebungsvariablen in %…% erlaubt).
    pub default_paths: &'static [&'static str],
    /// Ausführbare Dateien relativ zum Installationsordner.
    pub exe_rel: &'static [&'static str],
    /// Prozessnamen für die Starterkennung.
    pub process_names: &'static [&'static str],
    pub configs: &'static [(Base, &'static str)],
    pub reflex: Support,
    pub anti_lag2: Support,
    pub tips: &'static [&'static str],
}

pub const GAMES: &[GameDef] = &[
    GameDef {
        id: "fortnite", name: "Fortnite", steam_appids: &[], epic_match: &["fortnite"], riot_product: None,
        default_paths: &[r"%ProgramFiles%\Epic Games\Fortnite"],
        exe_rel: &[r"FortniteGame\Binaries\Win64\FortniteClient-Win64-Shipping.exe"],
        process_names: &["FortniteClient-Win64-Shipping.exe"],
        configs: &[(Base::LocalAppData, r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Rendering mode “Performance” gives clearly more FPS on weaker hardware; DirectX 12 pays off on current GPUs.",
            "NVIDIA Reflex “On” lowers system latency when the GPU is fully loaded.",
            "An FPS limit just below the stable frame rate keeps frame times even.",
            "Ping: Epic recommends a wired connection, avoiding large downloads/streams while playing and turning on QoS or gaming mode on the router if it has one.",
            "Pick a Subregion Preference in Fortnite under Settings → Game → Language and Region – may increase queue times.",
            "Epic: keep “Epic Quality Assets” / High Resolution Textures installed (Launcher → Fortnite → Options); otherwise assets install mid-game and can cause lag.",
            "Test your ping to Epic’s official server endpoints in WRATH under Network → Fortnite servers.",
        ],
    },
    GameDef {
        id: "cs2", name: "Counter-Strike 2", steam_appids: &[730], epic_match: &[], riot_product: None, default_paths: &[],
        exe_rel: &[r"game\bin\win64\cs2.exe"], process_names: &["cs2.exe"],
        configs: &[(Base::Install, r"game\csgo\cfg")],
        reflex: Support::Yes, anti_lag2: Support::Yes,
        tips: &[
            "CS2 is usually CPU-limited – less background load helps the most here.",
            "Enable NVIDIA Reflex or AMD Anti-Lag 2 in the game.",
            "Set fps_max just below your stable FPS; V-Sync off for the lowest latency.",
        ],
    },
    GameDef {
        id: "valorant", name: "Valorant", steam_appids: &[], epic_match: &[], riot_product: Some("valorant.live"),
        default_paths: &[r"C:\Riot Games\VALORANT\live"],
        exe_rel: &[r"ShooterGame\Binaries\Win64\VALORANT-Win64-Shipping.exe"],
        process_names: &["VALORANT-Win64-Shipping.exe"],
        configs: &[(Base::LocalAppData, r"VALORANT\Saved\Config")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Valorant is usually CPU-limited; high FPS benefit from little background load.",
            "Reflex “On + Boost” keeps CPU clocks high (more power draw).",
            "Vanguard (anti-cheat) is never touched by WRATH.",
        ],
    },
    GameDef {
        id: "minecraft", name: "Minecraft", steam_appids: &[], epic_match: &[], riot_product: None,
        default_paths: &[r"%APPDATA%\.minecraft"], exe_rel: &[], process_names: &["Minecraft.Windows.exe", "javaw.exe"],
        configs: &[(Base::RoamingAppData, r".minecraft\options.txt")],
        reflex: Support::No, anti_lag2: Support::No,
        tips: &[
            "Java Edition: performance mods like Sodium raise FPS considerably.",
            "Don’t over-allocate RAM in the launcher – 4–8 GB are enough for most modpacks.",
            "View distance is the biggest FPS factor.",
        ],
    },
    GameDef {
        id: "gta5", name: "GTA V", steam_appids: &[271590, 3240220], epic_match: &["gta", "9d2d0eb64d5c44529cece33fe2a46482"], riot_product: None,
        default_paths: &[r"%ProgramFiles%\Rockstar Games\Grand Theft Auto V"],
        exe_rel: &["GTA5.exe", "GTA5_Enhanced.exe"], process_names: &["GTA5.exe", "GTA5_Enhanced.exe"],
        configs: &[(Base::Documents, r"Rockstar Games\GTA V\settings.xml")],
        reflex: Support::Unknown, anti_lag2: Support::Unknown,
        tips: &[
            "Watch the VRAM meter in the graphics menu – exceeding it causes streaming stutter.",
            "MSAA and grass quality cost the most performance.",
        ],
    },
    GameDef {
        id: "apex", name: "Apex Legends", steam_appids: &[1172470], epic_match: &[], riot_product: None, default_paths: &[],
        exe_rel: &["r5apex_dx12.exe", "r5apex.exe"], process_names: &["r5apex.exe", "r5apex_dx12.exe"],
        configs: &[(Base::UserProfile, r"Saved Games\Respawn\Apex\local")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Enable NVIDIA Reflex in the game.",
            "An FPS limit (launch option +fps_max) just below the stable value smooths frame times.",
        ],
    },
    GameDef {
        id: "cod", name: "Call of Duty", steam_appids: &[1938090], epic_match: &[], riot_product: None,
        default_paths: &[r"%ProgramFiles(x86)%\Call of Duty"],
        exe_rel: &["cod.exe"], process_names: &["cod.exe"],
        configs: &[(Base::Documents, r"Call of Duty\players")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Enable NVIDIA Reflex in the game.",
            "“On-Demand Texture Streaming” loads textures while playing – adds network and disk load.",
        ],
    },
    GameDef {
        id: "rocket_league", name: "Rocket League", steam_appids: &[252950], epic_match: &["rocket league", "sugar"], riot_product: None,
        default_paths: &[r"%ProgramFiles%\Epic Games\rocketleague"],
        exe_rel: &[r"Binaries\Win64\RocketLeague.exe"], process_names: &["RocketLeague.exe"],
        configs: &[(Base::Documents, r"My Games\Rocket League\TAGame\Config\TASystemSettings.ini")],
        reflex: Support::No, anti_lag2: Support::Unknown,
        tips: &[
            "Set the FPS limit to a multiple of the monitor refresh rate or “Uncapped”.",
            "No Reflex – the driver low-latency mode (NVIDIA) or Anti-Lag (AMD) can help when the GPU is the limit.",
        ],
    },
    GameDef {
        id: "overwatch2", name: "Overwatch 2", steam_appids: &[2357570], epic_match: &[], riot_product: None,
        default_paths: &[r"%ProgramFiles(x86)%\Overwatch"],
        exe_rel: &["Overwatch.exe", r"_retail_\Overwatch.exe"], process_names: &["Overwatch.exe"],
        configs: &[(Base::Documents, r"Overwatch\Settings\Settings_v0.ini")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Ctrl+Shift+N shows the real system latency in game – ideal for before/after.",
            "NVIDIA Reflex “Enabled + Boost” available.",
        ],
    },
    GameDef {
        id: "r6siege", name: "Rainbow Six Siege", steam_appids: &[359550], epic_match: &[], riot_product: None,
        default_paths: &[r"%ProgramFiles(x86)%\Ubisoft\Ubisoft Game Launcher\games\Tom Clancy's Rainbow Six Siege"],
        exe_rel: &["RainbowSix.exe", "RainbowSix_Vulkan.exe"], process_names: &["RainbowSix.exe", "RainbowSix_Vulkan.exe"],
        configs: &[(Base::Documents, r"My Games\Rainbow Six - Siege")],
        reflex: Support::Yes, anti_lag2: Support::Unknown,
        tips: &[
            "Compare the Vulkan and DirectX versions – speed differs by GPU.",
            "Enable NVIDIA Reflex in the game.",
        ],
    },
    GameDef {
        id: "pubg", name: "PUBG: Battlegrounds", steam_appids: &[578080], epic_match: &[], riot_product: None, default_paths: &[],
        exe_rel: &[r"TslGame\Binaries\Win64\TslGame.exe"], process_names: &["TslGame.exe"],
        configs: &[(Base::LocalAppData, r"TslGame\Saved\Config\WindowsNoEditor\GameUserSettings.ini")],
        reflex: Support::Unknown, anti_lag2: Support::Unknown,
        tips: &[
            "Check in the graphics menu which latency options your game version offers.",
            "View distance and shadows cost the most on large maps.",
        ],
    },
    GameDef {
        id: "lol", name: "League of Legends", steam_appids: &[], epic_match: &[], riot_product: Some("league_of_legends.live"),
        default_paths: &[r"C:\Riot Games\League of Legends"],
        exe_rel: &[r"Game\League of Legends.exe"], process_names: &["League of Legends.exe"],
        configs: &[(Base::Install, r"Config\game.cfg"), (Base::Install, r"Config\PersistedSettings.json")],
        reflex: Support::No, anti_lag2: Support::Unknown,
        tips: &[
            "Very light game – an FPS limit (e.g. 144 or 240) saves power and heat with no downside.",
        ],
    },
];

pub fn find(id: &str) -> Option<&'static GameDef> {
    GAMES.iter().find(|g| g.id == id)
}

/// Erlaubte Zeichen für eigene Spiel-IDs.
pub fn custom_id(name: &str) -> String {
    let s: String = name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("custom_{}", s.trim_matches('_'))
}

/// Ersetzt `%VAR%` mit Werten aus `lookup`. Unbekannte Variablen → None.
pub fn expand_env(path: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::new();
    let mut rest = path;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('%')?;
        out.push_str(&lookup(&after[..end])?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_unique_and_complete() {
        let ids: HashSet<_> = GAMES.iter().map(|g| g.id).collect();
        assert_eq!(ids.len(), GAMES.len());
        assert_eq!(GAMES.len(), 12);
        for g in GAMES {
            assert!(!g.process_names.is_empty(), "{}", g.id);
            assert!(!g.tips.is_empty(), "{}", g.id);
            for (_, rel) in g.configs {
                assert!(!rel.contains(".."), "{}", g.id);
            }
        }
    }

    #[test]
    fn ids() {
        assert_eq!(custom_id("My Game 2!"), "custom_my_game_2");
    }

    #[test]
    fn env() {
        let f = |k: &str| (k == "ProgramFiles").then(|| r"C:\Program Files".to_string());
        assert_eq!(expand_env(r"%ProgramFiles%\Epic", f).as_deref(), Some(r"C:\Program Files\Epic"));
        assert_eq!(expand_env(r"%Nope%\x", f), None);
        assert_eq!(expand_env(r"C:\plain", f).as_deref(), Some(r"C:\plain"));
    }
}
