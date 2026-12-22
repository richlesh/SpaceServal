//! SpaceServal's settings and license check, on top of GlowingCatRustKit.
//!
//! The kit keeps the shared part of the settings file (license, use counter,
//! theme, font size) and the license-key scheme; [`Prefs`] holds
//! SpaceServal's own settings. Both are stored together in
//! `~/.config/glowingcat/spaceserval-settings.json`.

use glowingcat_rust_kit as kit;
use serde::{Deserialize, Serialize};

use crate::license::LICENSE_SALT;

/// The settings file: the kit's shared fields plus [`Prefs`].
pub type Settings = kit::Settings<Prefs>;

/// The expected 16-character license key for an email address.
#[cfg(test)]
pub fn expected_key(email: &str) -> String {
    kit::license::expected_key(LICENSE_SALT, email)
}

/// Show a key as `XXXX-XXXX-XXXX-XXXX`.
pub fn format_key(raw: &str) -> String {
    kit::license::format_key(raw)
}

/// A key without dashes or spaces, uppercased.
pub fn normalize_key(key: &str) -> String {
    kit::license::normalize_key(key)
}

/// Whether `key` is a valid SpaceServal license for `email`.
pub fn is_valid(key: &str, email: &str) -> bool {
    kit::license::is_valid(LICENSE_SALT, key, email)
}

/// SpaceServal's own settings, stored next to the kit's in the same file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefs {
    /// Whether mounted network shares (SMB/NFS/…) appear in the main window.
    /// Defaults to off so existing settings files keep the local-only list.
    #[serde(default)]
    pub show_network_shares: bool,
    /// The Highlight color per theme; blank follows the OS selection color.
    /// Not written while both themes follow the OS.
    #[serde(
        default,
        skip_serializing_if = "kit::highlight::UserHighlight::is_unset"
    )]
    pub highlight: kit::highlight::UserHighlight,
}

impl kit::AppSettings for Prefs {
    const SLUG: &'static str = "spaceserval";
    const LICENSE_SALT: &'static str = LICENSE_SALT;

    fn sanitize(&mut self) {
        self.highlight = std::mem::take(&mut self.highlight).sanitized();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_settings_file_loads_and_saves_unchanged() {
        let old = r#"{
            "license_key": "", "license_email": "", "use_count": 3,
            "theme": "Light", "font_size": "Medium", "show_network_shares": true
        }"#;
        let s = Settings::from_json(old);
        assert!(s.show_network_shares);
        assert!(!s.theme_is_dark());
        assert_eq!(s.font_size_index(), 2);
        let as_value = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
        assert_eq!(as_value(&s.to_json().unwrap()), as_value(old));
    }

    #[test]
    fn a_chosen_highlight_is_saved_and_a_bad_one_dropped() {
        let s = Settings::from_json(r##"{"highlight": {"light": "abcdef", "dark": "nope"}}"##);
        assert_eq!(s.highlight.light, "#ABCDEF");
        assert_eq!(s.highlight.dark, "", "invalid falls back to the OS color");
        let saved: serde_json::Value = serde_json::from_str(&s.to_json().unwrap()).unwrap();
        assert_eq!(saved["highlight"]["light"], "#ABCDEF");
    }

    #[test]
    fn the_license_uses_spaceservals_salt() {
        let email = "user@example.com";
        let key = format_key(&expected_key(email));
        assert!(is_valid(&key, email));
        assert!(is_valid(&normalize_key(&key), "  User@Example.com "));
        assert_eq!(
            expected_key(email),
            kit::license::expected_key(LICENSE_SALT, email)
        );
    }

    #[test]
    fn settings_are_kept_in_the_glowingcat_config_folder() {
        let home = std::env::temp_dir().join(format!("spaceserval-kit-{}", std::process::id()));
        kit::paths::set_home_for_thread(Some(home.clone()));
        assert_eq!(
            Settings::path(),
            home.join(".config/glowingcat/spaceserval-settings.json")
        );
        kit::paths::set_home_for_thread(None);
        let _ = std::fs::remove_dir_all(&home);
    }
}
