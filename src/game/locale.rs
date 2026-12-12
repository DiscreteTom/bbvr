//! The language the machine itself is set to.
//!
//! A player picks a language once, and the profile holds it from then on. The
//! one launch with nothing saved to read asks the machine instead, because the
//! settings panel is already written in whatever language is in force.
//!
//! Each platform keeps its own answer. Windows keeps the *display language* of
//! the account — the language Windows itself is speaking — Android keeps the
//! locale its settings wrote and the one the device shipped with, and the rest
//! name it in the variables POSIX gives them. All three are read as a locale
//! *tag*, and only its language subtag decides anything here. Regional and
//! script variants of a supported language all select that language.

use crate::sim::options::Language;

/// The language the machine is set to, or English when the machine names an
/// unsupported language or no language at all.
pub fn system() -> Language {
    let Some(tag) = system_tag() else {
        log::info!("the machine names no language; speaking English");
        return Language::En;
    };
    let language = from_tag(&tag);
    log::info!("the machine is set to {tag}: speaking {}", language.name());
    language
}

/// Which of the game's languages a locale tag names.
///
/// The language subtag is the whole answer, so a region, a script, a codeset or
/// a calendar modifier never has to be understood: `zh-Hant-TW` is Chinese
/// because it names `zh`, `pt-BR` is Portuguese because it names `pt`, and an
/// unsupported language falls back to English.
fn from_tag(tag: &str) -> Language {
    match subtag(tag) {
        Some(language) if language.eq_ignore_ascii_case("zh") => Language::Zh,
        Some(language) if language.eq_ignore_ascii_case("ru") => Language::Ru,
        Some(language) if language.eq_ignore_ascii_case("es") => Language::Es,
        Some(language) if language.eq_ignore_ascii_case("pt") => Language::Pt,
        Some(language) if language.eq_ignore_ascii_case("ja") => Language::Ja,
        Some(language) if language.eq_ignore_ascii_case("ko") => Language::Ko,
        Some(language) if language.eq_ignore_ascii_case("de") => Language::De,
        Some(language) if language.eq_ignore_ascii_case("it") => Language::It,
        _ => Language::En,
    }
}

/// The language subtag of a locale tag: `zh` out of `zh_CN.UTF-8@euro`, and
/// `None` for a tag that names no language at all — an empty one, or the
/// `C`/`POSIX` locale, which is the absence of a language rather than one of
/// its own.
fn subtag(tag: &str) -> Option<&str> {
    let language = tag
        .trim()
        .split(['-', '_', '.', '@', ':'])
        .next()
        .unwrap_or("");
    let names_no_language = language.is_empty()
        || language.eq_ignore_ascii_case("c")
        || language.eq_ignore_ascii_case("posix");
    (!names_no_language).then_some(language)
}

/// The locale the machine is set to, as a tag like `zh-CN` or `en-US`, or
/// `None` when nothing here names one.
#[cfg(windows)]
fn system_tag() -> Option<String> {
    // Windows' own answer is the display language of the user's account — what
    // the settings app lists first, and the language Windows itself speaks —
    // and it hands it back as an `LANGID`. Its name is what the game reads, so
    // a Windows set to Chinese is a Chinese machine here however its region and
    // its formats are set. `kernel32` is linked into every Windows binary
    // already; both calls live there.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(lcid: u32, name: *mut u16, count: i32, flags: u32) -> i32;
    }
    /// `LOCALE_NAME_MAX_LENGTH` from `winnls.h`: the longest a locale name can
    /// be, its terminator included.
    const NAME_MAX: usize = 85;

    // `MAKELCID(langid, SORT_DEFAULT)`: the sort order lives in the high word
    // and `SORT_DEFAULT` is zero, so the `LANGID` is the `LCID`.
    let langid = unsafe { GetUserDefaultUILanguage() } as u32;
    let mut name = [0u16; NAME_MAX];
    // The answer counts the terminator; zero is a name it could not give.
    let len = unsafe { LCIDToLocaleName(langid, name.as_mut_ptr(), NAME_MAX as i32, 0) };
    if len <= 0 {
        return env_tag();
    }
    Some(String::from_utf16_lossy(&name[..len as usize - 1]))
}

/// The locale an Android device is set to.
///
/// Android keeps it in a system property: `persist.sys.locale` is the one the
/// system's own language picker writes when a player changes it, and
/// `ro.product.locale` is the one the device shipped with, so a device whose
/// language has never been changed is still answered. Both are read through
/// bionic's own property API, which is not part of the NDK's headers but is how
/// every process on the platform reads a property: the values live in an area
/// mapped into every process, and `__system_property_get` only copies one out.
#[cfg(target_os = "android")]
fn system_tag() -> Option<String> {
    ["persist.sys.locale", "ro.product.locale"]
        .into_iter()
        .filter_map(property)
        .find(|tag| subtag(tag).is_some())
        .or_else(env_tag)
}

/// One Android system property's value, or `None` when it is unset.
#[cfg(target_os = "android")]
fn property(name: &str) -> Option<String> {
    use std::ffi::{c_char, CStr, CString};

    unsafe extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> i32;
    }
    /// `PROP_VALUE_MAX` from bionic: a property value is at most this long, its
    /// terminator included.
    const VALUE_MAX: usize = 92;

    let name = CString::new(name).ok()?;
    let mut value = [0 as c_char; VALUE_MAX];
    // The length it copied, or zero when the property is not set at all.
    let len = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
    if len <= 0 {
        return None;
    }
    unsafe { CStr::from_ptr(value.as_ptr()) }
        .to_str()
        .ok()
        .map(str::to_owned)
}

/// The locale the machine is set to everywhere else: the one the environment
/// names, because a desktop has nowhere better to keep it.
#[cfg(not(any(windows, target_os = "android")))]
fn system_tag() -> Option<String> {
    env_tag()
}

/// What the environment names, in the order POSIX gives it: `LC_ALL` beats
/// `LC_MESSAGES` beats `LANG`.
fn env_tag() -> Option<String> {
    env_tag_from(|name| std::env::var(name))
}

/// [`env_tag`] against whichever lookup answers, so the order and the values it
/// steps over can be tested without a machine set to match.
fn env_tag_from(mut get: impl FnMut(&str) -> Result<String, std::env::VarError>) -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| get(name).ok())
        // A variable that names no language is stepped over rather than taken
        // as the answer, so an `LC_ALL=C` over a `LANG` that does name one
        // still leaves the machine speaking its own language.
        .find(|tag| subtag(tag).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The language subtag selects the supported game language whatever region,
    /// script or encoding the full system tag carries.
    #[test]
    fn supported_language_tags_select_their_language() {
        for tag in [
            "zh",
            "ZH",
            "zh-CN",
            "zh_CN.UTF-8",
            "zh-Hans-CN",
            "zh-Hant-TW",
            " zh-TW@calendar=roc ",
            "zh_CN.UTF-8:zh_CN",
        ] {
            assert_eq!(from_tag(tag), Language::Zh, "{tag} is Chinese");
        }
        for (tag, language) in [
            ("en-US", Language::En),
            ("EN_us.UTF-8", Language::En),
            ("ru-RU", Language::Ru),
            ("es_419.UTF-8", Language::Es),
            ("pt-BR", Language::Pt),
            ("ja-JP", Language::Ja),
            ("ko-KR", Language::Ko),
            ("de-DE", Language::De),
            ("it-IT", Language::It),
        ] {
            assert_eq!(from_tag(tag), language, "{tag}");
        }
        for tag in [
            "fr-FR", "cherokee", "", "   ", "C", "C.UTF-8", "POSIX", "c_utf8",
        ] {
            assert_eq!(from_tag(tag), Language::En, "{tag} falls back to English");
        }
    }

    /// The environment names the machine's language in POSIX's own order, and
    /// a variable that names none — unset, empty, or set to `C` — is stepped
    /// over rather than read as an answer.
    #[test]
    fn the_environment_is_read_in_the_order_posix_gives_it() {
        assert_eq!(
            env_of(&[("LANG", "zh_CN.UTF-8")]).as_deref(),
            Some("zh_CN.UTF-8")
        );
        assert_eq!(
            env_of(&[("LC_MESSAGES", "zh_CN.UTF-8")]).as_deref(),
            Some("zh_CN.UTF-8")
        );
        assert_eq!(
            env_of(&[
                ("LC_ALL", "en_US.UTF-8"),
                ("LC_MESSAGES", "zh_CN.UTF-8"),
                ("LANG", "zh_CN.UTF-8"),
            ])
            .as_deref(),
            Some("en_US.UTF-8"),
            "the first variable that names a language is the one that counts"
        );
        assert_eq!(
            env_of(&[("LC_ALL", "C"), ("LANG", "zh_CN.UTF-8")]).as_deref(),
            Some("zh_CN.UTF-8"),
            "`C` names no language, so it is not the machine's answer"
        );
        assert_eq!(
            env_of(&[("LC_ALL", ""), ("LANG", "")]).as_deref(),
            None,
            "and neither is a variable set to nothing"
        );
        assert_eq!(env_of(&[]).as_deref(), None, "nor an unset one");
    }

    /// Whatever this machine answers, the game answers it in one of its own
    /// languages, and it is the one the machine's own tag names.
    #[test]
    fn the_machine_speaks_one_of_the_game_s_languages() {
        let language = system();
        assert!(Language::ALL.contains(&language), "{language:?}");
        if let Some(tag) = system_tag() {
            assert_eq!(language, from_tag(&tag), "the machine is set to {tag}");
        }
    }

    /// Windows can always name the language it displays, so the answer there is
    /// the system's own rather than a fallback — and the call that fetches it
    /// is the one thing here a test can hold to that.
    #[test]
    #[cfg(windows)]
    fn windows_names_the_language_it_displays() {
        let tag = system_tag().expect("Windows names its display language");
        assert!(subtag(&tag).is_some(), "the tag names a language: {tag}");
    }

    /// [`env_tag_from`] against a fixed set of variables, so a test reads like
    /// the environment it is standing in for.
    fn env_of(pairs: &[(&str, &str)]) -> Option<String> {
        env_tag_from(|name| {
            pairs
                .iter()
                .find(|(set, _)| *set == name)
                .map(|(_, value)| value.to_string())
                .ok_or(std::env::VarError::NotPresent)
        })
    }
}
