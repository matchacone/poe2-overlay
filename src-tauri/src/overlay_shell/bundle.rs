use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::storage::{validate_layouts, validate_settings, AppSettings, WidgetLayout};
use crate::error::AppError;
use crate::gear_compare::profiles::validate_profile;
use crate::gear_compare::StatWeightProfile;
use crate::market_client::aggregator::format_unix_iso8601;

const POE2_NATIVE_DARK_JSON: &str = include_str!("../../../data/themes/poe2-native-dark.json");
const CLEAN_MINIMAL_DARK_JSON: &str = include_str!("../../../data/themes/clean-minimal-dark.json");

pub const REQUIRED_THEME_TOKENS: [&str; 16] = [
    "--poe-surface",
    "--poe-surface-elevated",
    "--poe-surface-subtle",
    "--poe-border",
    "--poe-border-strong",
    "--poe-accent",
    "--poe-accent-bright",
    "--poe-text",
    "--poe-text-muted",
    "--poe-good",
    "--poe-warn",
    "--poe-bad",
    "--poe-shadow",
    "--poe-radius",
    "--poe-font-ui",
    "--poe-font-heading",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemePack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: u32,
    pub tokens: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfigBundle {
    pub version: u32,
    pub exported_at: String,
    pub settings: AppSettings,
    pub layouts: Vec<WidgetLayout>,
    #[serde(default)]
    pub stat_profiles: Vec<StatWeightProfile>,
    #[serde(default)]
    pub custom_themes: Vec<ThemePack>,
}

pub fn builtin_themes() -> Vec<ThemePack> {
    let native: ThemePack =
        serde_json::from_str(POE2_NATIVE_DARK_JSON).expect("builtin poe2-native-dark valid");
    let minimal: ThemePack =
        serde_json::from_str(CLEAN_MINIMAL_DARK_JSON).expect("builtin clean-minimal-dark valid");
    vec![native, minimal]
}

fn is_kebab_case(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn contains_disallowed_css(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.contains(';')
        || value.contains('{')
        || value.contains('}')
        || lower.contains("url(")
        || lower.contains("url ")
        || lower.contains("expression(")
}

pub fn validate_theme_pack(pack: &ThemePack) -> Result<ThemePack, AppError> {
    let id = pack.id.trim().to_ascii_lowercase();
    if !is_kebab_case(&id) {
        return Err(AppError::Config(
            "theme 'id' must be a non-empty kebab-case string".to_string(),
        ));
    }

    let name = pack.name.trim();
    if name.is_empty() {
        return Err(AppError::Config("theme 'name' cannot be empty".to_string()));
    }

    if pack.version < 1 {
        return Err(AppError::Config("theme 'version' must be >= 1".to_string()));
    }

    let mut clean_tokens = HashMap::with_capacity(pack.tokens.len());
    for (key, value) in &pack.tokens {
        if !key.starts_with("--poe-") {
            return Err(AppError::Config(format!(
                "invalid theme token key '{key}': keys must start with '--poe-'"
            )));
        }
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(AppError::Config(format!(
                "theme token '{key}' cannot be empty"
            )));
        }
        if contains_disallowed_css(trimmed) {
            return Err(AppError::Config(format!(
                "theme token '{key}' contains disallowed CSS syntax"
            )));
        }
        clean_tokens.insert(key.clone(), trimmed.to_string());
    }

    for required in REQUIRED_THEME_TOKENS {
        if !clean_tokens.contains_key(required) {
            return Err(AppError::Config(format!(
                "missing required theme token '{required}'"
            )));
        }
    }

    Ok(ThemePack {
        id,
        name: name.to_string(),
        description: pack.description.trim().to_string(),
        version: pack.version,
        tokens: clean_tokens,
    })
}

pub fn parse_theme_json(raw_json: &str) -> Result<ThemePack, AppError> {
    let parsed: ThemePack = serde_json::from_str(raw_json)
        .map_err(|err| AppError::Config(format!("invalid theme JSON: {err}")))?;
    validate_theme_pack(&parsed)
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::Internal(format!("failed to create themes dir: {err}")))?;
    }
    let serialized = serde_json::to_string_pretty(value)
        .map_err(|err| AppError::Internal(format!("failed to serialize themes: {err}")))?;
    let tmp_path = path.with_file_name(format!(
        "{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("themes.json")
    ));
    fs::write(&tmp_path, serialized)
        .map_err(|err| AppError::Internal(format!("failed to write temp theme file: {err}")))?;
    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp_path, path).map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            AppError::Internal(format!("failed to replace theme file: {err}"))
        })?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ThemeStore {
    base_dir: PathBuf,
}

impl ThemeStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn path(&self) -> PathBuf {
        self.base_dir.join("themes.json")
    }

    pub fn load(&self) -> Vec<ThemePack> {
        let path = self.path();
        if !path.exists() {
            return Vec::new();
        }
        let raw = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                tracing::warn!("failed to read themes.json ({err}); starting empty");
                return Vec::new();
            }
        };
        let parsed = match serde_json::from_str::<Vec<ThemePack>>(&raw) {
            Ok(list) => list,
            Err(err) => {
                tracing::warn!("corrupt themes.json ({err}); backing up and resetting");
                if let Some(parent) = path.parent() {
                    let _ = fs::copy(&path, parent.join("themes.corrupt.json"));
                }
                return Vec::new();
            }
        };
        parsed
            .into_iter()
            .filter_map(|p| validate_theme_pack(&p).ok())
            .collect()
    }

    pub fn save(&self, themes: &[ThemePack]) -> Result<(), AppError> {
        write_json_atomic(&self.path(), &themes)
    }
}

pub fn upsert_theme(
    themes: &mut Vec<ThemePack>,
    incoming: ThemePack,
) -> Result<ThemePack, AppError> {
    let valid = validate_theme_pack(&incoming)?;
    if let Some(existing) = themes.iter_mut().find(|t| t.id == valid.id) {
        *existing = valid.clone();
    } else {
        themes.push(valid.clone());
    }
    Ok(valid)
}

pub fn export_bundle_json(
    settings: AppSettings,
    layouts: Vec<WidgetLayout>,
    stat_profiles: Vec<StatWeightProfile>,
    custom_themes: Vec<ThemePack>,
) -> Result<String, AppError> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let bundle = ConfigBundle {
        version: 1,
        exported_at: format_unix_iso8601(secs),
        settings,
        layouts,
        stat_profiles,
        custom_themes,
    };

    serde_json::to_string_pretty(&bundle)
        .map_err(|err| AppError::Internal(format!("failed to serialize config bundle: {err}")))
}

pub fn parse_and_validate_bundle(raw_json: &str) -> Result<ConfigBundle, AppError> {
    let parsed: ConfigBundle = serde_json::from_str(raw_json)
        .map_err(|err| AppError::Config(format!("invalid config bundle JSON: {err}")))?;

    if parsed.version < 1 {
        return Err(AppError::Config(
            "bundle 'version' must be >= 1".to_string(),
        ));
    }

    let settings = validate_settings(&parsed.settings)?;
    let layouts = validate_layouts(&parsed.layouts)?;

    let mut stat_profiles = Vec::with_capacity(parsed.stat_profiles.len());
    for profile in &parsed.stat_profiles {
        stat_profiles.push(validate_profile(profile)?);
    }

    let mut custom_themes = Vec::with_capacity(parsed.custom_themes.len());
    for theme in &parsed.custom_themes {
        custom_themes.push(validate_theme_pack(theme)?);
    }

    Ok(ConfigBundle {
        version: parsed.version,
        exported_at: parsed.exported_at,
        settings,
        layouts,
        stat_profiles,
        custom_themes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear_compare::profiles::default_profile;
    use crate::overlay_shell::storage::default_layouts;

    #[test]
    fn round_trips_full_config_bundle_including_custom_css_and_profiles() {
        let mut settings = AppSettings::default();
        settings.league = Some("Standard".to_string());
        settings.custom_css = ".poe-panel { backdrop-filter: none; }".to_string();
        settings.active_theme_id = "clean-minimal-dark".to_string();

        let layouts = default_layouts();
        let profiles = vec![default_profile()];
        let custom_theme = builtin_themes()[0].clone();

        let json = export_bundle_json(
            settings.clone(),
            layouts.clone(),
            profiles.clone(),
            vec![custom_theme],
        )
        .expect("export bundle");

        let restored = parse_and_validate_bundle(&json).expect("import bundle");
        assert_eq!(restored.settings.league.as_deref(), Some("Standard"));
        assert_eq!(restored.settings.custom_css, settings.custom_css);
        assert_eq!(restored.layouts.len(), layouts.len());
        assert_eq!(restored.stat_profiles.len(), 1);
        assert_eq!(restored.custom_themes.len(), 1);
    }

    #[test]
    fn rejects_invalid_bundle_and_theme_css_injection() {
        assert!(parse_and_validate_bundle("{bad json").is_err());

        let mut evil = builtin_themes()[0].clone();
        evil.id = "evil-theme".to_string();
        evil.tokens.insert(
            "--poe-accent".to_string(),
            "#fff; background: url(https://evil.test)".to_string(),
        );
        assert!(validate_theme_pack(&evil).is_err());
    }
}
