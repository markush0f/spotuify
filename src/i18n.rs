//! Dynamic TOML-backed internationalization (i18n) for Spotuify.
//!
//! Locale files live in `locales/<lang>.toml`, are embedded at compile time via
//! `include_str!`, and flattened once into a key-value map (`"section.key"`).
//!
//! Usage:
//! - `lang.t("sidebar.your_library")` -> `&str` (falls back to English, then key)
//! - `lang.tf("library.playing", &[("title", &title)])` -> `String`
//! - `lang.pairs("player_bar.footer_wide")` -> `&[(String, String)]`

use std::collections::HashMap;
use std::sync::OnceLock;

const RAW_EN: &str = include_str!("../locales/en.toml");
const RAW_ES: &str = include_str!("../locales/es.toml");

static LOCALE_EN: OnceLock<LocaleMap> = OnceLock::new();
static LOCALE_ES: OnceLock<LocaleMap> = OnceLock::new();

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Es,
}

struct LocaleMap {
    strings: HashMap<String, String>,
    pairs: HashMap<String, Vec<(String, String)>>,
}

impl LocaleMap {
    fn parse(name: &str, raw: &str) -> Self {
        let root: toml::Table = toml::from_str(raw)
            .unwrap_or_else(|e| panic!("Invalid locale file locales/{name}: {e}"));
        let mut strings = HashMap::new();
        let mut pairs = HashMap::new();
        flatten_table("", &root, &mut strings, &mut pairs);
        Self { strings, pairs }
    }
}

fn flatten_table(
    prefix: &str,
    table: &toml::Table,
    strings: &mut HashMap<String, String>,
    pairs: &mut HashMap<String, Vec<(String, String)>>,
) {
    for (k, v) in table {
        let full_key = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        match v {
            toml::Value::String(s) => {
                strings.insert(full_key, s.clone());
            }
            toml::Value::Table(sub) => {
                flatten_table(&full_key, sub, strings, pairs);
            }
            toml::Value::Array(arr) => {
                let mut out = Vec::with_capacity(arr.len());
                for item in arr {
                    if let Some(pair) = item.as_array() {
                        if let (Some(a), Some(b)) = (
                            pair.first().and_then(|x| x.as_str()),
                            pair.get(1).and_then(|x| x.as_str()),
                        ) {
                            out.push((a.to_string(), b.to_string()));
                        }
                    }
                }
                pairs.insert(full_key, out);
            }
            _ => {}
        }
    }
}

impl Language {
    /// Parses a language code such as `"en"`, `"en-US"`, `"es"`, `"es_ES"`, `"english"`, `"español"`.
    pub fn from_code(raw: &str) -> Option<Self> {
        let norm = raw.trim().to_ascii_lowercase();
        let primary = norm.split(['-', '_', '.']).next().unwrap_or(norm.as_str());
        match primary {
            "en" | "english" | "ingles" | "inglés" => Some(Self::En),
            "es" | "spanish" | "espanol" | "español" => Some(Self::Es),
            _ => None,
        }
    }

    /// Resolves the active language from CLI args (`--lang <code|=>`) and `SPOTUIFY_LANG`.
    /// Always defaults to [`Language::En`].
    pub fn resolve(args: &[String]) -> Self {
        let env_val = std::env::var("SPOTUIFY_LANG").ok();
        Self::resolve_from(args, env_val.as_deref())
    }

    fn resolve_from(args: &[String], env_lang: Option<&str>) -> Self {
        let mut iter = args.iter().skip(1);
        while let Some(arg) = iter.next() {
            if let Some(val) = arg.strip_prefix("--lang=") {
                if let Some(lang) = Self::from_code(val) {
                    return lang;
                }
            } else if arg == "--lang" {
                if let Some(val) = iter.next() {
                    if let Some(lang) = Self::from_code(val) {
                        return lang;
                    }
                }
            }
        }
        if let Some(val) = env_lang {
            if let Some(lang) = Self::from_code(val) {
                return lang;
            }
        }
        Self::En
    }

    fn map(self) -> &'static LocaleMap {
        match self {
            Self::En => LOCALE_EN.get_or_init(|| LocaleMap::parse("en.toml", RAW_EN)),
            Self::Es => LOCALE_ES.get_or_init(|| LocaleMap::parse("es.toml", RAW_ES)),
        }
    }

    /// Looks up a TOML property by dotted key (e.g. `"sidebar.your_library"`).
    /// Falls back to English if missing in the active locale, or returns `key`.
    pub fn t<'a>(self, key: &'a str) -> &'a str {
        if let Some(val) = self.map().strings.get(key) {
            return val.as_str();
        }
        if self != Self::En {
            if let Some(val) = Self::En.map().strings.get(key) {
                return val.as_str();
            }
        }
        key
    }

    /// Looks up a TOML template by key and replaces `{name}` placeholders.
    pub fn tf(self, key: &str, vars: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_string();
        for (k, v) in vars {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        out
    }

    /// Looks up a TOML array of `[key, label]` pairs (e.g. `"player_bar.footer_wide"`).
    pub fn pairs(self, key: &str) -> &'static [(String, String)] {
        if let Some(val) = self.map().pairs.get(key) {
            return val.as_slice();
        }
        if self != Self::En {
            if let Some(val) = Self::En.map().pairs.get(key) {
                return val.as_slice();
            }
        }
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_locales_have_matching_keys() {
        let en = Language::En.map();
        let es = Language::Es.map();

        let en_keys: HashSet<&String> = en.strings.keys().collect();
        let es_keys: HashSet<&String> = es.strings.keys().collect();
        assert_eq!(en_keys, es_keys, "en.toml and es.toml string keys diverged");

        let en_pair_keys: HashSet<&String> = en.pairs.keys().collect();
        let es_pair_keys: HashSet<&String> = es.pairs.keys().collect();
        assert_eq!(
            en_pair_keys, es_pair_keys,
            "en.toml and es.toml pair keys diverged"
        );
    }

    #[test]
    fn parses_supported_language_codes() {
        assert_eq!(Language::from_code("en"), Some(Language::En));
        assert_eq!(Language::from_code("EN-US"), Some(Language::En));
        assert_eq!(Language::from_code("english"), Some(Language::En));
        assert_eq!(Language::from_code("es"), Some(Language::Es));
        assert_eq!(Language::from_code("es_ES.UTF-8"), Some(Language::Es));
        assert_eq!(Language::from_code("español"), Some(Language::Es));
        assert_eq!(Language::from_code("fr"), None);
    }

    #[test]
    fn resolves_cli_over_env_and_defaults_to_english() {
        let bin = vec!["spotuify".to_string()];
        assert_eq!(Language::resolve_from(&bin, None), Language::En);
        assert_eq!(Language::resolve_from(&bin, Some("es")), Language::Es);
        assert_eq!(Language::resolve_from(&bin, Some("unknown")), Language::En);

        let flag_space = vec![
            "spotuify".to_string(),
            "--lang".to_string(),
            "es".to_string(),
        ];
        assert_eq!(
            Language::resolve_from(&flag_space, Some("en")),
            Language::Es
        );

        let flag_eq = vec!["spotuify".to_string(), "--lang=en".to_string()];
        assert_eq!(Language::resolve_from(&flag_eq, Some("es")), Language::En);
    }
}
