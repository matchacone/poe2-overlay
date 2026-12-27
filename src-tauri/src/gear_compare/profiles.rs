use std::fs;
use std::path::{Path, PathBuf};

use crate::error::AppError;

use super::StatWeightProfile;

const STARTER_BALANCED_JSON: &str = include_str!("../../../data/profiles/starter-balanced.json");
pub const DEFAULT_PROFILE_ID: &str = "starter-balanced";

pub fn default_profile() -> StatWeightProfile {
    serde_json::from_str(STARTER_BALANCED_JSON)
        .expect("bundled starter-balanced.json must be valid")
}

fn is_valid_profile_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn validate_profile(profile: &StatWeightProfile) -> Result<StatWeightProfile, AppError> {
    let id = profile.id.trim().to_ascii_lowercase();
    if !is_valid_profile_id(&id) {
        return Err(AppError::Config(
            "profile 'id' must be non-empty kebab-case (a-z, 0-9, -, _)".to_string(),
        ));
    }

    let name = profile.name.trim();
    if name.is_empty() {
        return Err(AppError::Config(
            "profile 'name' cannot be empty".to_string(),
        ));
    }

    if profile.version < 1 {
        return Err(AppError::Config(
            "profile 'version' must be >= 1".to_string(),
        ));
    }

    if !profile.open_prefix_value.is_finite() || !profile.open_suffix_value.is_finite() {
        return Err(AppError::Config(
            "openPrefixValue and openSuffixValue must be finite numbers".to_string(),
        ));
    }

    for (key, value) in &profile.weights {
        if key.trim().is_empty() {
            return Err(AppError::Config("weight key cannot be empty".to_string()));
        }
        if !value.is_finite() {
            return Err(AppError::Config(format!(
                "weight value for '{key}' must be a finite number"
            )));
        }
    }

    let mut clean = profile.clone();
    clean.id = id;
    clean.name = name.to_string();
    clean.description = profile.description.trim().to_string();
    Ok(clean)
}

pub fn parse_profile_json(raw_json: &str) -> Result<StatWeightProfile, AppError> {
    let parsed: StatWeightProfile = serde_json::from_str(raw_json)
        .map_err(|err| AppError::Config(format!("invalid stat profile JSON: {err}")))?;
    validate_profile(&parsed)
}

fn ensure_default_profile(mut profiles: Vec<StatWeightProfile>) -> Vec<StatWeightProfile> {
    if !profiles.iter().any(|p| p.id == DEFAULT_PROFILE_ID) {
        profiles.insert(0, default_profile());
    }
    profiles
}

fn write_json_atomic<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::Internal(format!("failed to create profile dir: {err}")))?;
    }
    let serialized = serde_json::to_string_pretty(value)
        .map_err(|err| AppError::Internal(format!("failed to serialize profiles: {err}")))?;
    let tmp_path = path.with_file_name(format!(
        "{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("stat_profiles.json")
    ));
    fs::write(&tmp_path, serialized)
        .map_err(|err| AppError::Internal(format!("failed to write temp profile file: {err}")))?;
    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp_path, path).map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            AppError::Internal(format!("failed to replace profile file: {err}"))
        })?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    base_dir: PathBuf,
}

impl ProfileStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn path(&self) -> PathBuf {
        self.base_dir.join("stat_profiles.json")
    }

    pub fn load(&self) -> Vec<StatWeightProfile> {
        let path = self.path();
        if !path.exists() {
            return vec![default_profile()];
        }
        let raw = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                tracing::warn!("failed to read stat_profiles.json ({err}); using default");
                return vec![default_profile()];
            }
        };
        let parsed = match serde_json::from_str::<Vec<StatWeightProfile>>(&raw) {
            Ok(list) => list,
            Err(err) => {
                tracing::warn!("corrupt stat_profiles.json ({err}); backing up and resetting");
                if let Some(parent) = path.parent() {
                    let _ = fs::copy(&path, parent.join("stat_profiles.corrupt.json"));
                }
                return vec![default_profile()];
            }
        };

        let valid: Vec<StatWeightProfile> = parsed
            .into_iter()
            .filter_map(|p| validate_profile(&p).ok())
            .collect();
        ensure_default_profile(valid)
    }

    pub fn save(&self, profiles: &[StatWeightProfile]) -> Result<(), AppError> {
        write_json_atomic(&self.path(), &profiles)
    }
}

pub fn upsert_profile(
    profiles: &mut Vec<StatWeightProfile>,
    incoming: StatWeightProfile,
) -> Result<StatWeightProfile, AppError> {
    let valid = validate_profile(&incoming)?;
    if let Some(existing) = profiles.iter_mut().find(|p| p.id == valid.id) {
        *existing = valid.clone();
    } else {
        profiles.push(valid.clone());
    }
    Ok(valid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "poe2_overlay_profiles_{label}_{}_{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn loads_default_profile_and_persists_custom_profile() {
        let dir = temp_dir("roundtrip");
        let store = ProfileStore::new(dir.clone());
        let mut profiles = store.load();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, DEFAULT_PROFILE_ID);

        let custom = parse_profile_json(
            r#"{
                "id": "boss-dps",
                "name": "Boss DPS",
                "description": "Prioritizes weapon DPS and crit.",
                "version": 1,
                "weights": { "weapon_total_dps": 1.2, "max_life": 0.5 },
                "openPrefixValue": 4.0,
                "openSuffixValue": 2.0
            }"#,
        )
        .expect("parse valid profile");

        upsert_profile(&mut profiles, custom).expect("upsert");
        store.save(&profiles).expect("save");

        let reloaded = store.load();
        assert_eq!(reloaded.len(), 2);
        assert!(reloaded.iter().any(|p| p.id == "boss-dps"));

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_invalid_json_and_bad_profile_fields() {
        assert!(parse_profile_json("{not valid").is_err());
        assert!(parse_profile_json(
            r#"{"id":"Bad ID!","name":"X","description":"","version":1,"weights":{},"openPrefixValue":0,"openSuffixValue":0}"#
        )
        .is_err());
        assert!(parse_profile_json(
            r#"{"id":"ok","name":"","description":"","version":1,"weights":{},"openPrefixValue":0,"openSuffixValue":0}"#
        )
        .is_err());
        assert!(parse_profile_json(
            r#"{"id":"ok","name":"Zero","description":"","version":0,"weights":{},"openPrefixValue":0,"openSuffixValue":0}"#
        )
        .is_err());
    }
}
