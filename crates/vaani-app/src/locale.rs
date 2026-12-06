//! The languages the user is likely to speak, from the system's language, region and
//! keyboard settings. Whisper's automatic language guess is checked against them.

use std::sync::OnceLock;

use vaani_core::config::Config;

/// Language codes such as "en" and "hi", English first, at most four.
pub fn spoken(config: &Config) -> Vec<String> {
    static SYSTEM: OnceLock<Vec<String>> = OnceLock::new();
    let system = SYSTEM.get_or_init(|| {
        let tags = system_tags();
        let langs = from_tags(&tags);
        tracing::debug!(?tags, ?langs, "languages from the system");
        langs
    });
    let mut out = system.clone();
    // Hindi typed in Latin letters is only asked for by people who speak it.
    if config.general.hindi_script == "latin" && !out.iter().any(|l| l == "hi") {
        out.push("hi".into());
    }
    out.truncate(4);
    out
}

/// English, then the languages and regions named by locale tags ("en-IN", "hi_IN.UTF-8",
/// "-IN" for a region alone).
fn from_tags(tags: &[String]) -> Vec<String> {
    let mut out = vec!["en".to_string()];
    let mut add = |code: Option<&'static str>| {
        if let Some(c) = code {
            if !out.iter().any(|l| l == c) {
                out.push(c.into());
            }
        }
    };
    for tag in tags {
        let (lang, region) = split(tag);
        add(vaani_stt::cloud::whisper_code(&lang));
        add(region_language(&region));
    }
    out
}

/// The language most people in a region speak besides English, where the region's locale
/// tag alone doesn't say (Indian Windows is usually set to "en-IN").
fn region_language(region: &str) -> Option<&'static str> {
    match region {
        "IN" => Some("hi"),
        "PK" => Some("ur"),
        "BD" => Some("bn"),
        "NP" => Some("ne"),
        _ => None,
    }
}

/// Language and region of a locale tag: ("en", "IN") for "en_IN.UTF-8".
fn split(tag: &str) -> (String, String) {
    let tag = tag.split(['.', '@']).next().unwrap_or_default();
    let mut parts = tag.split(['-', '_']);
    let first = parts.next().unwrap_or_default();
    let lang = if (2..=3).contains(&first.len()) && first.chars().all(|c| c.is_ascii_alphabetic()) {
        first.to_ascii_lowercase()
    } else {
        String::new()
    };
    let region = parts
        .find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()))
        .map(str::to_ascii_uppercase)
        .unwrap_or_default();
    (lang, region)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn system_tags() -> Vec<String> {
    use windows::Win32::Globalization::{
        GetUserDefaultGeoName, GetUserDefaultLocaleName, LCIDToLocaleName,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayoutList, HKL};

    /// Run `f` on a buffer and return the text it wrote; `f` returns the count with the NUL.
    fn read(f: impl FnOnce(&mut [u16]) -> i32) -> Option<String> {
        let mut buf = [0u16; 85];
        let n = f(&mut buf);
        (n > 1 && n as usize <= buf.len()).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
    }

    let mut tags = Vec::new();
    // SAFETY: each call writes at most the given buffer's length into it.
    unsafe {
        // The regional format, such as "en-IN".
        tags.extend(read(|b| GetUserDefaultLocaleName(b)));
        // The home location, such as "IN".
        tags.extend(read(|b| GetUserDefaultGeoName(b)).map(|r| format!("-{r}")));
        // Installed keyboards: a Hindi keyboard means the user writes Hindi.
        let count = GetKeyboardLayoutList(None);
        if count > 0 {
            let mut layouts = vec![HKL(std::ptr::null_mut()); count as usize];
            let got = GetKeyboardLayoutList(Some(&mut layouts)).max(0) as usize;
            for hkl in layouts.iter().take(got) {
                // The low word is the input language.
                let lcid = (hkl.0 as usize & 0xffff) as u32;
                tags.extend(read(|b| LCIDToLocaleName(lcid, Some(b), 0)));
            }
        }
    }
    tags
}

#[cfg(not(windows))]
fn system_tags() -> Vec<String> {
    ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .flat_map(|v| {
            v.split(':')
                .filter(|t| !t.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn languages_from_locale_tags() {
        assert_eq!(from_tags(&tags(&["en-US"])), ["en"]);
        assert_eq!(from_tags(&tags(&["en-IN", "-IN"])), ["en", "hi"]);
        assert_eq!(from_tags(&tags(&["hi_IN.UTF-8", "en_IN:en"])), ["en", "hi"]);
        assert_eq!(from_tags(&tags(&["es_ES.UTF-8"])), ["en", "es"]);
        assert_eq!(from_tags(&tags(&["C.UTF-8", "POSIX"])), ["en"]);
        assert_eq!(from_tags(&tags(&["zh-Hans-CN", "-001"])), ["en", "zh"]);
        assert_eq!(from_tags(&tags(&["nb-NO"])), ["en", "no"]);
    }

    #[test]
    fn latin_hindi_adds_hindi() {
        let mut c = Config::default();
        c.general.hindi_script = "latin".into();
        assert!(spoken(&c).iter().any(|l| l == "hi"));
    }
}
