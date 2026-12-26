use serde::{Deserialize, Serialize};

pub const POE2_WINDOW_CLASS: &str = "POEWindowClass";

const KNOWN_POE2_EXES: [&str; 5] = [
    "pathofexilesteam.exe",
    "pathofexile.exe",
    "pathofexile_x64steam.exe",
    "pathofexile_x64.exe",
    "pathofexileegs.exe",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GameWindowSnapshot {
    pub hwnd: isize,
    pub bounds: PhysicalRect,
    pub is_focused: bool,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OverlayWindowState {
    pub game_found: bool,
    pub game_focused: bool,
    pub overlay_focused: bool,
    pub overlay_visible: bool,
    pub demo_mode: bool,
    pub bounds: Option<PhysicalRect>,
}

impl Default for OverlayWindowState {
    fn default() -> Self {
        Self {
            game_found: false,
            game_focused: false,
            overlay_focused: false,
            overlay_visible: true,
            demo_mode: true,
            bounds: None,
        }
    }
}

/// Platform-agnostic interface for discovering PoE 2, reading focus/cursor, and restoring focus.
pub trait WindowTracker: Send + Sync {
    fn find_game_window(&self) -> Option<GameWindowSnapshot>;
    fn foreground_hwnd(&self) -> Option<isize>;
    fn cursor_position(&self) -> Option<(i32, i32)>;
    fn focus_window(&self, hwnd: isize) -> bool;
}

/// Matches Path of Exile 2 windows without falsely matching browsers or unrelated apps.
pub fn is_poe2_window(class_name: &str, title: &str, exe_name: Option<&str>) -> bool {
    if class_name != POE2_WINDOW_CLASS {
        return false;
    }

    let trimmed_title = title.trim();
    if trimmed_title == "Path of Exile 2" || trimmed_title.starts_with("Path of Exile 2 ") {
        return true;
    }

    if trimmed_title.is_empty() {
        if let Some(exe) = exe_name {
            let lower = exe.to_ascii_lowercase();
            return KNOWN_POE2_EXES.iter().any(|candidate| lower == *candidate);
        }
    }

    false
}

/// Computes desired overlay visibility and focus state from the latest tracker snapshot.
pub fn compute_window_state(
    game: Option<&GameWindowSnapshot>,
    foreground_hwnd: Option<isize>,
    overlay_hwnd: Option<isize>,
    demo_mode: bool,
) -> OverlayWindowState {
    let game_found = game.is_some();
    let game_focused = game.is_some_and(|g| g.is_focused || foreground_hwnd == Some(g.hwnd));
    let overlay_focused = overlay_hwnd.is_some() && foreground_hwnd == overlay_hwnd;
    let overlay_visible = demo_mode || (game_found && (game_focused || overlay_focused));
    let bounds = game.map(|g| g.bounds.clone());

    OverlayWindowState {
        game_found,
        game_focused,
        overlay_focused,
        overlay_visible,
        demo_mode,
        bounds,
    }
}

#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct StubWindowTracker;

impl WindowTracker for StubWindowTracker {
    fn find_game_window(&self) -> Option<GameWindowSnapshot> {
        None
    }

    fn foreground_hwnd(&self) -> Option<isize> {
        None
    }

    fn cursor_position(&self) -> Option<(i32, i32)> {
        None
    }

    fn focus_window(&self, _hwnd: isize) -> bool {
        false
    }
}

pub fn create_platform_tracker() -> Box<dyn WindowTracker> {
    #[cfg(windows)]
    {
        Box::new(super::win32::Win32WindowTracker)
    }
    #[cfg(not(windows))]
    {
        Box::new(StubWindowTracker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockWindowTracker {
        game: Option<GameWindowSnapshot>,
        foreground: Option<isize>,
    }

    impl WindowTracker for MockWindowTracker {
        fn find_game_window(&self) -> Option<GameWindowSnapshot> {
            self.game.clone()
        }

        fn foreground_hwnd(&self) -> Option<isize> {
            self.foreground
        }

        fn cursor_position(&self) -> Option<(i32, i32)> {
            Some((100, 100))
        }

        fn focus_window(&self, _hwnd: isize) -> bool {
            true
        }
    }

    fn sample_game(hwnd: isize, is_focused: bool) -> GameWindowSnapshot {
        GameWindowSnapshot {
            hwnd,
            bounds: PhysicalRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                scale_factor: 1.0,
            },
            is_focused,
            title: "Path of Exile 2".to_string(),
        }
    }

    #[test]
    fn poe2_window_matcher_accepts_poe2_and_rejects_browsers() {
        assert!(is_poe2_window(
            "POEWindowClass",
            "Path of Exile 2",
            Some("PathOfExileSteam.exe")
        ));
        assert!(is_poe2_window(
            "POEWindowClass",
            "Path of Exile 2 - Trial",
            None
        ));
        assert!(is_poe2_window(
            "POEWindowClass",
            "",
            Some("PathOfExileSteam.exe")
        ));
        assert!(!is_poe2_window(
            "Chrome_WidgetWin_1",
            "Path of Exile 2",
            Some("chrome.exe")
        ));
        assert!(!is_poe2_window(
            "POEWindowClass",
            "Path of Exile",
            Some("PathOfExileSteam.exe")
        ));
    }

    #[test]
    fn hides_overlay_when_game_not_found_and_demo_off() {
        let tracker = MockWindowTracker {
            game: None,
            foreground: Some(42),
        };
        let state = compute_window_state(
            tracker.find_game_window().as_ref(),
            tracker.foreground_hwnd(),
            Some(99),
            false,
        );
        assert!(!state.game_found);
        assert!(!state.overlay_visible);
        assert!(state.bounds.is_none());
    }

    #[test]
    fn shows_overlay_in_demo_mode_without_game() {
        let tracker = MockWindowTracker {
            game: None,
            foreground: Some(42),
        };
        let state = compute_window_state(
            tracker.find_game_window().as_ref(),
            tracker.foreground_hwnd(),
            Some(99),
            true,
        );
        assert!(!state.game_found);
        assert!(state.overlay_visible);
        assert!(state.demo_mode);
    }

    #[test]
    fn shows_and_attaches_when_game_focused_and_hides_on_alt_tab() {
        let focused_game = sample_game(1001, true);
        let attached = compute_window_state(Some(&focused_game), Some(1001), Some(2002), false);
        assert!(attached.game_found);
        assert!(attached.game_focused);
        assert!(attached.overlay_visible);
        assert_eq!(attached.bounds.as_ref().map(|b| b.width), Some(1920));

        let alt_tabbed_game = sample_game(1001, false);
        let hidden = compute_window_state(Some(&alt_tabbed_game), Some(3003), Some(2002), false);
        assert!(hidden.game_found);
        assert!(!hidden.game_focused);
        assert!(!hidden.overlay_focused);
        assert!(!hidden.overlay_visible);
    }

    #[test]
    fn stays_visible_when_overlay_itself_is_focused() {
        let game = sample_game(1001, false);
        let state = compute_window_state(Some(&game), Some(2002), Some(2002), false);
        assert!(state.game_found);
        assert!(!state.game_focused);
        assert!(state.overlay_focused);
        assert!(state.overlay_visible);
    }
}
