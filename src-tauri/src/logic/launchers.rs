//! Parser für Launcher-Metadaten (Steam VDF/ACF, Riot YAML).

/// Alle `"path"`-Einträge aus `steamapps/libraryfolders.vdf`.
pub fn steam_library_paths(vdf: &str) -> Vec<String> {
    vdf.lines()
        .filter_map(|l| {
            let tokens = quoted_tokens(l);
            (tokens.len() >= 2 && tokens[0].eq_ignore_ascii_case("path")).then(|| tokens[1].clone())
        })
        .collect()
}

/// Wert eines Top-Level-Schlüssels aus einer `appmanifest_*.acf`.
pub fn acf_value(acf: &str, key: &str) -> Option<String> {
    acf.lines().find_map(|l| {
        let t = quoted_tokens(l);
        (t.len() >= 2 && t[0].eq_ignore_ascii_case(key)).then(|| t[1].clone())
    })
}

/// Liest `"a"  "b"` inkl. VDF-Escapes (`\\`, `\"`).
fn quoted_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut tok = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(n) = chars.next() {
                        tok.push(n);
                    }
                }
                '"' => break,
                _ => tok.push(c),
            }
        }
        out.push(tok);
    }
    out
}

/// Riot: `product_install_full_path: "C:/Riot Games/VALORANT/live"`
pub fn riot_install_path(yaml: &str) -> Option<String> {
    yaml.lines().find_map(|l| {
        let l = l.trim();
        let rest = l.strip_prefix("product_install_full_path:")?;
        let v = rest.trim().trim_matches('"').trim_matches('\'').replace('/', "\\");
        (!v.is_empty()).then_some(v)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vdf() {
        let v = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"apps"
		{
			"730"		"35000000000"
		}
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
}"#;
        assert_eq!(steam_library_paths(v), vec![r"C:\Program Files (x86)\Steam".to_string(), r"D:\SteamLibrary".into()]);
    }

    #[test]
    fn acf() {
        let a = "\"AppState\"\n{\n\t\"appid\"\t\t\"730\"\n\t\"name\"\t\t\"Counter-Strike 2\"\n\t\"installdir\"\t\t\"Counter-Strike Global Offensive\"\n\t\"LastPlayed\"\t\t\"1733140000\"\n}";
        assert_eq!(acf_value(a, "installdir").as_deref(), Some("Counter-Strike Global Offensive"));
        assert_eq!(acf_value(a, "lastplayed").as_deref(), Some("1733140000"));
        assert_eq!(acf_value(a, "missing"), None);
    }

    #[test]
    fn riot() {
        let y = "product_install_full_path: \"C:/Riot Games/VALORANT/live\"\nproduct_install_root: \"C:/Riot Games\"";
        assert_eq!(riot_install_path(y).as_deref(), Some(r"C:\Riot Games\VALORANT\live"));
    }
}
