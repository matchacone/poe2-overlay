pub mod bundle;
pub mod hit_test;
pub mod hotkeys;
pub mod storage;
#[cfg(windows)]
pub mod win32;
pub mod window_tracker;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

use bundle::{ThemePack, ThemeStore};
use hit_test::HitTestEngine;
use hotkeys::HotkeyBindings;
use serde::{Deserialize, Serialize};
use storage::{default_layouts, AppSettings, ConfigStore, WidgetLayout};
use window_tracker::{OverlayWindowState, WindowTracker};

use crate::gear_compare::profiles::{default_profile, ProfileStore};
use crate::gear_compare::snapshots::SnapshotStore;
use crate::gear_compare::{GearSlotSnapshot, StatWeightProfile};
use crate::market_client::trade2::Trade2Client;
use crate::market_client::MarketService;

pub const MODULE_IDS: [&str; 6] = [
    "overlay-shell",
    "item-parser",
    "market-client",
    "price-check",
    "currency-exchange",
    "gear-compare",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HealthStatus {
    pub app_name: String,
    pub version: String,
    pub status: String,
    pub modules: Vec<String>,
}

pub struct OverlayRuntimeState {
    pub window_state: Mutex<OverlayWindowState>,
    pub last_game_hwnd: Mutex<Option<isize>>,
    pub overlay_hwnd: Mutex<Option<isize>>,
    pub hit_test: Mutex<HitTestEngine>,
    pub hotkeys: Mutex<HotkeyBindings>,
    pub hotkeys_registered: Mutex<bool>,
    pub capture_in_progress: Arc<AtomicBool>,
    pub config_store: Mutex<Option<ConfigStore>>,
    pub settings: Mutex<AppSettings>,
    pub layouts: Mutex<Vec<WidgetLayout>>,
    pub tracker: Arc<dyn WindowTracker>,
    pub market: OnceLock<Arc<MarketService>>,
    pub trade2: OnceLock<Arc<Trade2Client>>,
    pub gear_snapshots: Mutex<Vec<GearSlotSnapshot>>,
    pub snapshot_store: OnceLock<SnapshotStore>,
    pub stat_profiles: Mutex<Vec<StatWeightProfile>>,
    pub profile_store: OnceLock<ProfileStore>,
    pub custom_themes: Mutex<Vec<ThemePack>>,
    pub theme_store: OnceLock<ThemeStore>,
}

impl OverlayRuntimeState {
    pub fn new(tracker: Arc<dyn WindowTracker>) -> Self {
        Self {
            window_state: Mutex::new(OverlayWindowState::default()),
            last_game_hwnd: Mutex::new(None),
            overlay_hwnd: Mutex::new(None),
            hit_test: Mutex::new(HitTestEngine::default()),
            hotkeys: Mutex::new(HotkeyBindings::default()),
            hotkeys_registered: Mutex::new(false),
            capture_in_progress: Arc::new(AtomicBool::new(false)),
            config_store: Mutex::new(None),
            settings: Mutex::new(AppSettings::default()),
            layouts: Mutex::new(default_layouts()),
            tracker,
            market: OnceLock::new(),
            trade2: OnceLock::new(),
            gear_snapshots: Mutex::new(Vec::new()),
            snapshot_store: OnceLock::new(),
            stat_profiles: Mutex::new(vec![default_profile()]),
            profile_store: OnceLock::new(),
            custom_themes: Mutex::new(Vec::new()),
            theme_store: OnceLock::new(),
        }
    }
}

pub fn build_health_status() -> HealthStatus {
    HealthStatus {
        app_name: env!("CARGO_PKG_NAME").to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        status: "ok".to_string(),
        modules: MODULE_IDS.iter().map(|id| (*id).to_string()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_status_reports_all_v01_modules() {
        let health = build_health_status();
        assert_eq!(health.app_name, "poe2-overlay");
        assert_eq!(health.version, "0.1.0");
        assert_eq!(health.status, "ok");
        assert_eq!(health.modules.len(), 6);
        assert!(health.modules.contains(&"overlay-shell".to_string()));
        assert!(health.modules.contains(&"gear-compare".to_string()));
    }
}
