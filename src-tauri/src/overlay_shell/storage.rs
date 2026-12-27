use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::hotkeys::{validate_bindings, HotkeyBindings};
use crate::error::AppError;

pub const DEFAULT_THEME_ID: &str = "poe2-native-dark";
pub const DEFAULT_PROFILE_ID: &str = "starter-balanced";
pub const MIN_CACHE_TTL_SECONDS: u64 = 30;
pub const MIN_WIDGET_OPACITY: f64 = 0.25;
pub const MAX_WIDGET_OPACITY: f64 = 1.0;
pub const MIN_WIDGET_SCALE: f64 = 0.75;
pub const MAX_WIDGET_SCALE: f64 = 1.5;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct CacheTtlSettings {
    pub currency: u64,
    pub uniques: u64,
}

impl Default for CacheTtlSettings {
    fn default() -> Self {
        Self {
            currency: 300,
            uniques: 600,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub league: Option<String>,
    pub demo_mode: bool,
    pub active_theme_id: String,
    pub active_profile_id: String,
    pub hotkeys: HotkeyBindings,
    pub ticker_pairs: Vec<(String, String)>,
    pub display_currency: String,
    pub cache_ttl_seconds: CacheTtlSettings,
    pub custom_css: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            league: None,
            demo_mode: true,
            active_theme_id: DEFAULT_THEME_ID.to_string(),
            active_profile_id: DEFAULT_PROFILE_ID.to_string(),
            hotkeys: HotkeyBindings::default(),
            ticker_pairs: vec![
                ("divine".to_string(), "exalted".to_string()),
                ("chaos".to_string(), "exalted".to_string()),
            ],
            display_currency: "exalted".to_string(),
            cache_ttl_seconds: CacheTtlSettings::default(),
            custom_css: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetLayout {
    pub id: String,
    pub enabled: bool,
    pub pinned: bool,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    pub opacity: f64,
    pub scale: f64,
}

pub fn default_layouts() -> Vec<WidgetLayout> {
    vec![
        WidgetLayout {
            id: "toolbar".to_string(),
            enabled: true,
            pinned: true,
            x: 320.0,
            y: 16.0,
            width: 640.0,
            height: None,
            opacity: 1.0,
            scale: 1.0,
        },
        WidgetLayout {
            id: "currency-ticker".to_string(),
            enabled: true,
            pinned: true,
            x: 980.0,
            y: 16.0,
            width: 280.0,
            height: None,
            opacity: 0.95,
            scale: 1.0,
        },
    ]
}

pub fn validate_settings(settings: &AppSettings) -> Result<AppSettings, AppError> {
    validate_bindings(&settings.hotkeys)?;

    let theme_id = settings.active_theme_id.trim();
    if theme_id.is_empty() {
        return Err(AppError::Config(
            "activeThemeId cannot be empty".to_string(),
        ));
    }

    let profile_id = settings.active_profile_id.trim();
    if profile_id.is_empty() {
        return Err(AppError::Config(
            "activeProfileId cannot be empty".to_string(),
        ));
    }

    let display_currency = settings.display_currency.trim().to_ascii_lowercase();
    if display_currency != "exalted" && display_currency != "divine" {
        return Err(AppError::Config(format!(
            "unsupported displayCurrency '{display_currency}'; expected 'exalted' or 'divine'"
        )));
    }

    let mut normalized = settings.clone();
    normalized.active_theme_id = theme_id.to_string();
    normalized.active_profile_id = profile_id.to_string();
    normalized.display_currency = display_currency;
    normalized.cache_ttl_seconds.currency = normalized
        .cache_ttl_seconds
        .currency
        .max(MIN_CACHE_TTL_SECONDS);
    normalized.cache_ttl_seconds.uniques = normalized
        .cache_ttl_seconds
        .uniques
        .max(MIN_CACHE_TTL_SECONDS);

    Ok(normalized)
}

pub fn validate_layouts(layouts: &[WidgetLayout]) -> Result<Vec<WidgetLayout>, AppError> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::with_capacity(layouts.len());

    for layout in layouts {
        let id = layout.id.trim();
        if id.is_empty() {
            return Err(AppError::Config("widget id cannot be empty".to_string()));
        }
        if !seen.insert(id.to_string()) {
            return Err(AppError::Config(format!(
                "duplicate widget layout id '{id}'"
            )));
        }

        if !layout.x.is_finite() || !layout.y.is_finite() {
            return Err(AppError::Config(format!(
                "widget '{id}' coordinates must be finite numbers"
            )));
        }
        if !layout.width.is_finite() || layout.width < 0.0 {
            return Err(AppError::Config(format!(
                "widget '{id}' width must be a non-negative finite number"
            )));
        }
        if let Some(height) = layout.height {
            if !height.is_finite() || height < 0.0 {
                return Err(AppError::Config(format!(
                    "widget '{id}' height must be a non-negative finite number"
                )));
            }
        }
        if !layout.opacity.is_finite() || !layout.scale.is_finite() {
            return Err(AppError::Config(format!(
                "widget '{id}' opacity and scale must be finite numbers"
            )));
        }

        let mut clean = layout.clone();
        clean.id = id.to_string();
        clean.opacity = clean.opacity.clamp(MIN_WIDGET_OPACITY, MAX_WIDGET_OPACITY);
        clean.scale = clean.scale.clamp(MIN_WIDGET_SCALE, MAX_WIDGET_SCALE);
        normalized.push(clean);
    }

    Ok(normalized)
}

fn merge_missing_defaults(mut saved: Vec<WidgetLayout>) -> Vec<WidgetLayout> {
    let existing_ids: HashSet<String> = saved.iter().map(|w| w.id.clone()).collect();
    for default_widget in default_layouts() {
        if !existing_ids.contains(&default_widget.id) {
            saved.push(default_widget);
        }
    }
    saved
}

fn backup_corrupt_file(path: &Path, backup_name: &str) {
    if let Some(parent) = path.parent() {
        let backup_path = parent.join(backup_name);
        let _ = fs::copy(path, backup_path);
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::Internal(format!("failed to create config dir: {err}")))?;
    }

    let serialized = serde_json::to_string_pretty(value)
        .map_err(|err| AppError::Internal(format!("failed to serialize json: {err}")))?;

    let tmp_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| format!("{n}.tmp"))
        .unwrap_or_else(|| "config.tmp".to_string());
    let tmp_path = path.with_file_name(tmp_name);

    fs::write(&tmp_path, serialized)
        .map_err(|err| AppError::Internal(format!("failed to write temp config file: {err}")))?;

    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp_path, path).map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            AppError::Internal(format!("failed to replace config file: {err}"))
        })?;
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    base_dir: PathBuf,
}

impl ConfigStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn settings_path(&self) -> PathBuf {
        self.base_dir.join("settings.json")
    }

    pub fn layouts_path(&self) -> PathBuf {
        self.base_dir.join("layout.json")
    }

    pub fn load_settings(&self) -> AppSettings {
        let path = self.settings_path();
        if !path.exists() {
            return AppSettings::default();
        }

        let raw = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                tracing::warn!("failed to read settings.json ({err}); using defaults");
                return AppSettings::default();
            }
        };

        let parsed = match serde_json::from_str::<AppSettings>(&raw) {
            Ok(value) => value,
            Err(err) => {
                tracing::warn!("corrupt settings.json ({err}); backing up and resetting");
                backup_corrupt_file(&path, "settings.corrupt.json");
                return AppSettings::default();
            }
        };

        match validate_settings(&parsed) {
            Ok(valid) => valid,
            Err(err) => {
                tracing::warn!("invalid settings.json ({err}); backing up and resetting");
                backup_corrupt_file(&path, "settings.corrupt.json");
                AppSettings::default()
            }
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<AppSettings, AppError> {
        let validated = validate_settings(settings)?;
        write_json_atomic(&self.settings_path(), &validated)?;
        Ok(validated)
    }

    pub fn load_layouts(&self) -> Vec<WidgetLayout> {
        let path = self.layouts_path();
        if !path.exists() {
            return default_layouts();
        }

        let raw = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                tracing::warn!("failed to read layout.json ({err}); using defaults");
                return default_layouts();
            }
        };

        let parsed = match serde_json::from_str::<Vec<WidgetLayout>>(&raw) {
            Ok(value) => value,
            Err(err) => {
                tracing::warn!("corrupt layout.json ({err}); backing up and resetting");
                backup_corrupt_file(&path, "layout.corrupt.json");
                return default_layouts();
            }
        };

        match validate_layouts(&parsed) {
            Ok(valid) => merge_missing_defaults(valid),
            Err(err) => {
                tracing::warn!("invalid layout.json ({err}); backing up and resetting");
                backup_corrupt_file(&path, "layout.corrupt.json");
                default_layouts()
            }
        }
    }

    pub fn save_layouts(&self, layouts: &[WidgetLayout]) -> Result<Vec<WidgetLayout>, AppError> {
        let validated = validate_layouts(layouts)?;
        write_json_atomic(&self.layouts_path(), &validated)?;
        Ok(validated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_store_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "poe2_overlay_storage_{label}_{}_{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn round_trips_settings_and_layouts_on_disk() {
        let dir = temp_store_dir("roundtrip");
        let store = ConfigStore::new(dir.clone());

        let settings = AppSettings {
            league: Some("Dawn of the Hunt".to_string()),
            demo_mode: false,
            active_theme_id: "clean-minimal-dark".to_string(),
            display_currency: "DIVINE".to_string(),
            cache_ttl_seconds: CacheTtlSettings {
                currency: 10,
                uniques: 900,
            },
            ..AppSettings::default()
        };

        let saved_settings = store.save_settings(&settings).expect("save settings");
        assert_eq!(saved_settings.display_currency, "divine");
        assert_eq!(
            saved_settings.cache_ttl_seconds.currency,
            MIN_CACHE_TTL_SECONDS
        );

        let loaded_settings = store.load_settings();
        assert_eq!(loaded_settings, saved_settings);

        let layouts = vec![
            WidgetLayout {
                id: "toolbar".to_string(),
                enabled: true,
                pinned: false,
                x: 120.5,
                y: 44.0,
                width: 580.0,
                height: Some(42.0),
                opacity: 0.85,
                scale: 1.1,
            },
            WidgetLayout {
                id: "currency-ticker".to_string(),
                enabled: true,
                pinned: true,
                x: 960.0,
                y: 16.0,
                width: 280.0,
                height: None,
                opacity: 0.95,
                scale: 1.0,
            },
        ];
        let saved_layouts = store.save_layouts(&layouts).expect("save layouts");
        assert_eq!(store.load_layouts(), saved_layouts);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recovers_gracefully_from_corrupt_settings_and_layout_json() {
        let dir = temp_store_dir("corrupt");
        fs::create_dir_all(&dir).expect("create temp dir");
        let store = ConfigStore::new(dir.clone());

        fs::write(store.settings_path(), "{not valid json").expect("write corrupt settings");
        fs::write(store.layouts_path(), "[{\"id\": 123}]").expect("write corrupt layout");

        let settings = store.load_settings();
        assert_eq!(settings, AppSettings::default());
        assert!(dir.join("settings.corrupt.json").exists());

        let layouts = store.load_layouts();
        assert_eq!(layouts, default_layouts());
        assert!(dir.join("layout.corrupt.json").exists());

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_invalid_settings_and_duplicate_widget_ids() {
        let bad_currency = AppSettings {
            display_currency: "chaos".to_string(),
            ..AppSettings::default()
        };
        assert!(validate_settings(&bad_currency).is_err());

        let duplicate_layouts = vec![
            WidgetLayout {
                id: "toolbar".to_string(),
                enabled: true,
                pinned: true,
                x: 0.0,
                y: 0.0,
                width: 400.0,
                height: None,
                opacity: 1.0,
                scale: 1.0,
            },
            WidgetLayout {
                id: "toolbar".to_string(),
                enabled: true,
                pinned: false,
                x: 10.0,
                y: 10.0,
                width: 400.0,
                height: None,
                opacity: 1.0,
                scale: 1.0,
            },
        ];
        assert!(validate_layouts(&duplicate_layouts).is_err());
    }

    #[test]
    fn clamps_opacity_and_scale_into_safe_bounds() {
        let layouts = vec![WidgetLayout {
            id: "toolbar".to_string(),
            enabled: true,
            pinned: true,
            x: 10.0,
            y: 10.0,
            width: 500.0,
            height: None,
            opacity: 0.05,
            scale: 3.0,
        }];
        let validated = validate_layouts(&layouts).expect("valid after clamping");
        assert!((validated[0].opacity - MIN_WIDGET_OPACITY).abs() < 1e-6);
        assert!((validated[0].scale - MAX_WIDGET_SCALE).abs() < 1e-6);
    }
}
