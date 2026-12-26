use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HitRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl HitRect {
    pub fn is_valid(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    pub fn contains(&self, local_x: f64, local_y: f64, padding: f64) -> bool {
        local_x >= self.x - padding
            && local_x <= self.x + self.width + padding
            && local_y >= self.y - padding
            && local_y <= self.y + self.height + padding
    }
}

/// Converts a screen-space physical cursor coordinate to overlay-local logical pixels.
pub fn physical_to_logical(
    cursor: (i32, i32),
    window_origin: (i32, i32),
    scale_factor: f64,
) -> (f64, f64) {
    let safe_scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let dx = (cursor.0 - window_origin.0) as f64;
    let dy = (cursor.1 - window_origin.1) as f64;
    (dx / safe_scale, dy / safe_scale)
}

#[derive(Debug)]
pub struct HitTestEngine {
    rects: Vec<HitRect>,
    force_interactive: bool,
    padding: f64,
    last_ignored: Option<bool>,
}

impl Default for HitTestEngine {
    fn default() -> Self {
        Self {
            rects: Vec::new(),
            force_interactive: false,
            padding: 2.0,
            last_ignored: None,
        }
    }
}

impl HitTestEngine {
    pub fn set_rects(&mut self, rects: Vec<HitRect>) {
        self.rects = rects.into_iter().filter(HitRect::is_valid).collect();
    }

    pub fn set_force_interactive(&mut self, interactive: bool) {
        self.force_interactive = interactive;
    }

    pub fn is_force_interactive(&self) -> bool {
        self.force_interactive
    }

    pub fn contains_point(&self, local_x: f64, local_y: f64) -> bool {
        self.rects
            .iter()
            .any(|rect| rect.contains(local_x, local_y, self.padding))
    }

    pub fn should_ignore_cursor(&self, cursor_local: Option<(f64, f64)>) -> bool {
        if self.force_interactive {
            return false;
        }
        match cursor_local {
            Some((x, y)) => !self.contains_point(x, y),
            None => true,
        }
    }

    /// Returns `Some(new_ignore)` only when the click-through state transitions.
    pub fn evaluate_transition(&mut self, cursor_local: Option<(f64, f64)>) -> Option<bool> {
        let ignore = self.should_ignore_cursor(cursor_local);
        if self.last_ignored == Some(ignore) {
            None
        } else {
            self.last_ignored = Some(ignore);
            Some(ignore)
        }
    }

    pub fn reset_last_state(&mut self, ignored: bool) {
        self.last_ignored = Some(ignored);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rect() -> HitRect {
        HitRect {
            x: 100.0,
            y: 20.0,
            width: 300.0,
            height: 40.0,
        }
    }

    #[test]
    fn defaults_to_click_through_when_no_hit_rects() {
        let engine = HitTestEngine::default();
        assert!(engine.should_ignore_cursor(Some((150.0, 30.0))));
        assert!(engine.should_ignore_cursor(None));
    }

    #[test]
    fn disables_click_through_when_cursor_enters_hit_rect_and_reenables_on_exit() {
        let mut engine = HitTestEngine::default();
        engine.set_rects(vec![
            sample_rect(),
            HitRect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 10.0,
            },
        ]);

        assert!(engine.should_ignore_cursor(Some((50.0, 30.0))));
        assert!(!engine.should_ignore_cursor(Some((150.0, 30.0))));
        assert!(!engine.should_ignore_cursor(Some((99.0, 19.0))));
        assert!(engine.should_ignore_cursor(Some((500.0, 500.0))));
    }

    #[test]
    fn force_interactive_overrides_cursor_position() {
        let mut engine = HitTestEngine::default();
        engine.set_force_interactive(true);
        assert!(!engine.should_ignore_cursor(Some((0.0, 0.0))));
        assert!(!engine.should_ignore_cursor(None));

        engine.set_force_interactive(false);
        assert!(engine.should_ignore_cursor(Some((0.0, 0.0))));
    }

    #[test]
    fn converts_physical_cursor_coordinates_at_125_and_150_percent_dpi() {
        let (x125, y125) = physical_to_logical((1250, 250), (0, 0), 1.25);
        assert!((x125 - 1000.0).abs() < 1e-6);
        assert!((y125 - 200.0).abs() < 1e-6);

        let (x150, y150) = physical_to_logical((1920 + 300, 150), (1920, 0), 1.5);
        assert!((x150 - 200.0).abs() < 1e-6);
        assert!((y150 - 100.0).abs() < 1e-6);
    }

    #[test]
    fn edge_triggers_only_on_state_change() {
        let mut engine = HitTestEngine::default();
        engine.set_rects(vec![sample_rect()]);

        assert_eq!(engine.evaluate_transition(Some((0.0, 0.0))), Some(true));
        assert_eq!(engine.evaluate_transition(Some((10.0, 10.0))), None);
        assert_eq!(engine.evaluate_transition(Some((150.0, 30.0))), Some(false));
        assert_eq!(engine.evaluate_transition(Some((200.0, 35.0))), None);
        assert_eq!(engine.evaluate_transition(Some((0.0, 0.0))), Some(true));
    }
}
