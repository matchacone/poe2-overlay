use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AppError;
use crate::item_parser::ParsedItem;
use crate::market_client::aggregator::format_unix_iso8601;

use super::{EquipmentSlot, GearSlotSnapshot};

fn now_iso_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_iso8601(secs)
}

fn write_json_atomic<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| AppError::Internal(format!("failed to create snapshot dir: {err}")))?;
    }
    let serialized = serde_json::to_string_pretty(value)
        .map_err(|err| AppError::Internal(format!("failed to serialize snapshots: {err}")))?;
    let tmp_path = path.with_file_name(format!(
        "{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("gear_snapshots.json")
    ));
    fs::write(&tmp_path, serialized)
        .map_err(|err| AppError::Internal(format!("failed to write temp snapshot file: {err}")))?;
    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp_path, path).map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            AppError::Internal(format!("failed to replace snapshot file: {err}"))
        })?;
    }
    Ok(())
}

fn backup_corrupt_file(path: &Path, backup_name: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::copy(path, parent.join(backup_name));
    }
}

#[derive(Debug, Clone)]
pub struct SnapshotStore {
    base_dir: PathBuf,
}

impl SnapshotStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }

    pub fn path(&self) -> PathBuf {
        self.base_dir.join("gear_snapshots.json")
    }

    pub fn load(&self) -> Vec<GearSlotSnapshot> {
        let path = self.path();
        if !path.exists() {
            return Vec::new();
        }
        let raw = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                tracing::warn!("failed to read gear_snapshots.json ({err}); starting empty");
                return Vec::new();
            }
        };
        match serde_json::from_str::<Vec<GearSlotSnapshot>>(&raw) {
            Ok(parsed) => parsed,
            Err(err) => {
                tracing::warn!("corrupt gear_snapshots.json ({err}); backing up and resetting");
                backup_corrupt_file(&path, "gear_snapshots.corrupt.json");
                Vec::new()
            }
        }
    }

    pub fn save(&self, snapshots: &[GearSlotSnapshot]) -> Result<(), AppError> {
        write_json_atomic(&self.path(), &snapshots)
    }
}

pub fn pin_snapshot(
    snapshots: &mut Vec<GearSlotSnapshot>,
    slot: EquipmentSlot,
    item: ParsedItem,
) -> GearSlotSnapshot {
    let snapshot = GearSlotSnapshot {
        slot,
        item,
        saved_at: now_iso_timestamp(),
    };
    snapshots.retain(|s| s.slot != slot);
    snapshots.push(snapshot.clone());
    snapshot
}

pub fn clear_snapshot(snapshots: &mut Vec<GearSlotSnapshot>, slot: EquipmentSlot) {
    snapshots.retain(|s| s.slot != slot);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_parser::parse_item;

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "poe2_overlay_snapshots_{label}_{}_{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn pins_overwrites_clears_and_persists_snapshots() {
        let dir = temp_dir("roundtrip");
        let store = SnapshotStore::new(dir.clone());
        let ring = parse_item(include_str!(
            "../../../fixtures/items/rare_ring_advanced.txt"
        ))
        .unwrap();
        let xbow = parse_item(include_str!("../../../fixtures/items/rare_crossbow.txt")).unwrap();

        let mut list = Vec::new();
        pin_snapshot(&mut list, EquipmentSlot::Ring1, ring.clone());
        pin_snapshot(&mut list, EquipmentSlot::WeaponMain, xbow);
        assert_eq!(list.len(), 2);

        // Overwrite Ring1 slot.
        pin_snapshot(&mut list, EquipmentSlot::Ring1, ring);
        assert_eq!(list.len(), 2);

        store.save(&list).expect("save snapshots");
        let loaded = store.load();
        assert_eq!(loaded.len(), 2);

        clear_snapshot(&mut list, EquipmentSlot::WeaponMain);
        assert_eq!(list.len(), 1);
        store.save(&list).expect("save cleared snapshots");
        assert_eq!(store.load().len(), 1);
        assert_eq!(store.load()[0].slot, EquipmentSlot::Ring1);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recovers_gracefully_from_corrupt_snapshot_file() {
        let dir = temp_dir("corrupt");
        fs::create_dir_all(&dir).expect("mkdir");
        let store = SnapshotStore::new(dir.clone());
        fs::write(store.path(), "{not json").expect("write corrupt");

        let loaded = store.load();
        assert!(loaded.is_empty());
        assert!(dir.join("gear_snapshots.corrupt.json").exists());

        let _ = fs::remove_dir_all(dir);
    }
}
