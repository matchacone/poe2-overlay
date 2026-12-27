use std::collections::HashSet;
use std::str::FromStr;
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::OverlayRuntimeState;
use crate::error::AppError;
use crate::item_parser::clipboard::{capture_platform_item_text, CaptureError};
use crate::item_parser::{parse_item, ParseError, ParsedItem};

pub const HOTKEY_TRIGGERED_EVENT: &str = "overlay://hotkey-triggered";
pub const TOAST_EVENT: &str = "overlay://toast";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyAction {
    PriceCheck,
    CurrencyExchange,
    GearCompare,
    EditLayout,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyBindings {
    pub price_check: String,
    pub currency_exchange: String,
    pub gear_compare: String,
    pub edit_layout: String,
}

impl Default for HotkeyBindings {
    fn default() -> Self {
        Self {
            price_check: "Ctrl+D".to_string(),
            currency_exchange: "Ctrl+E".to_string(),
            gear_compare: "Ctrl+Shift+D".to_string(),
            edit_layout: "Ctrl+Shift+L".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyEventPayload {
    pub action: HotkeyAction,
    pub item: Option<ParsedItem>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ToastPayload {
    pub level: String,
    pub message: String,
}

pub fn validate_bindings(
    bindings: &HotkeyBindings,
) -> Result<Vec<(HotkeyAction, String)>, AppError> {
    let entries = [
        (HotkeyAction::PriceCheck, bindings.price_check.trim()),
        (
            HotkeyAction::CurrencyExchange,
            bindings.currency_exchange.trim(),
        ),
        (HotkeyAction::GearCompare, bindings.gear_compare.trim()),
        (HotkeyAction::EditLayout, bindings.edit_layout.trim()),
    ];

    let mut seen = HashSet::new();
    let mut validated = Vec::with_capacity(entries.len());

    for (action, raw) in entries {
        if raw.is_empty() {
            return Err(AppError::Config(format!(
                "hotkey for {action:?} cannot be empty"
            )));
        }

        let normalized = raw.to_ascii_lowercase();
        if !seen.insert(normalized) {
            return Err(AppError::Config(format!(
                "duplicate hotkey binding detected: {raw}"
            )));
        }

        validated.push((action, raw.to_string()));
    }

    Ok(validated)
}

pub fn register_bindings(app: &AppHandle, bindings: &HotkeyBindings) -> Result<(), AppError> {
    let validated = validate_bindings(bindings)?;
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    for (action, raw_shortcut) in validated {
        let shortcut = Shortcut::from_str(&raw_shortcut)
            .map_err(|err| AppError::Config(format!("invalid hotkey '{raw_shortcut}': {err}")))?;

        manager
            .on_shortcut(shortcut, move |app_handle, _shortcut, event| {
                if event.state() != ShortcutState::Pressed {
                    return;
                }

                let (should_fire, game_focused, capture_flag) = {
                    let runtime = app_handle.state::<OverlayRuntimeState>();
                    let (fire, focused) = runtime
                        .window_state
                        .lock()
                        .map(|state| {
                            (
                                state.demo_mode || state.game_focused || state.overlay_focused,
                                state.game_focused,
                            )
                        })
                        .unwrap_or((false, false));
                    (fire, focused, runtime.capture_in_progress.clone())
                };

                if !should_fire {
                    return;
                }

                let needs_item_capture = game_focused
                    && matches!(action, HotkeyAction::PriceCheck | HotkeyAction::GearCompare);

                if needs_item_capture {
                    if capture_flag
                        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                        .is_err()
                    {
                        return;
                    }

                    let handle = app_handle.clone();
                    std::thread::spawn(move || {
                        let capture_result = capture_platform_item_text();
                        capture_flag.store(false, Ordering::SeqCst);

                        match capture_result {
                            Ok(raw_text) => match parse_item(&raw_text) {
                                Ok(parsed) => {
                                    let _ = handle.emit(
                                        HOTKEY_TRIGGERED_EVENT,
                                        HotkeyEventPayload {
                                            action,
                                            item: Some(parsed),
                                            error: None,
                                        },
                                    );
                                }
                                Err(ParseError::NotAnItem | ParseError::NoItemUnderCursor) => {
                                    let _ = handle.emit(
                                        TOAST_EVENT,
                                        ToastPayload {
                                            level: "info".to_string(),
                                            message: "No Path of Exile 2 item under cursor."
                                                .to_string(),
                                        },
                                    );
                                }
                                Err(err) => {
                                    let _ = handle.emit(
                                        TOAST_EVENT,
                                        ToastPayload {
                                            level: "warn".to_string(),
                                            message: err.to_string(),
                                        },
                                    );
                                }
                            },
                            Err(CaptureError::Parse(
                                ParseError::NoItemUnderCursor | ParseError::NotAnItem,
                            )) => {
                                let _ = handle.emit(
                                    TOAST_EVENT,
                                    ToastPayload {
                                        level: "info".to_string(),
                                        message: "No Path of Exile 2 item under cursor."
                                            .to_string(),
                                    },
                                );
                            }
                            Err(err) => {
                                let _ = handle.emit(
                                    TOAST_EVENT,
                                    ToastPayload {
                                        level: "warn".to_string(),
                                        message: err.to_string(),
                                    },
                                );
                            }
                        }
                    });
                } else {
                    let _ = app_handle.emit(
                        HOTKEY_TRIGGERED_EVENT,
                        HotkeyEventPayload {
                            action,
                            item: None,
                            error: None,
                        },
                    );
                }
            })
            .map_err(|err| {
                AppError::Config(format!("failed to register hotkey '{raw_shortcut}': {err}"))
            })?;
    }

    Ok(())
}

pub fn unregister_all(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_match_resolved_spec_and_validate() {
        let defaults = HotkeyBindings::default();
        assert_eq!(defaults.price_check, "Ctrl+D");
        assert_eq!(defaults.currency_exchange, "Ctrl+E");
        assert_eq!(defaults.gear_compare, "Ctrl+Shift+D");
        assert_eq!(defaults.edit_layout, "Ctrl+Shift+L");

        let parsed = validate_bindings(&defaults).expect("defaults must validate");
        assert_eq!(parsed.len(), 4);
    }

    #[test]
    fn rejects_duplicate_bindings_case_insensitively() {
        let bindings = HotkeyBindings {
            currency_exchange: "ctrl+d".to_string(),
            ..HotkeyBindings::default()
        };
        let err = validate_bindings(&bindings).expect_err("duplicate must fail");
        assert!(err.to_string().contains("duplicate"));
    }

    #[test]
    fn rejects_empty_binding() {
        let bindings = HotkeyBindings {
            edit_layout: "   ".to_string(),
            ..HotkeyBindings::default()
        };
        let err = validate_bindings(&bindings).expect_err("empty must fail");
        assert!(err.to_string().contains("cannot be empty"));
    }
}
