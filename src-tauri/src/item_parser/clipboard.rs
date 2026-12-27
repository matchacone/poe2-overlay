use std::thread;
use std::time::{Duration, Instant};

use thiserror::Error;

use super::ParseError;

const ITEM_CLASS_HEADER: &str = "Item Class:";
const SENTINEL_PREFIX: &str = "__POE2_OVERLAY_SENTINEL__";

#[derive(Debug, Clone, Copy)]
pub struct CaptureConfig {
    pub poll_interval: Duration,
    pub timeout: Duration,
    pub restore_delay: Duration,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_millis(15),
            timeout: Duration::from_millis(200),
            restore_delay: Duration::from_millis(20),
        }
    }
}

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard unavailable: {0}")]
    Unavailable(String),
    #[error("failed to send copy shortcut: {0}")]
    SendInput(String),
}

pub trait ClipboardAccess {
    fn get_text(&mut self) -> Result<Option<String>, ClipboardError>;
    fn set_text(&mut self, text: &str) -> Result<(), ClipboardError>;
    fn clear(&mut self) -> Result<(), ClipboardError>;
}

pub trait CopyKeySender {
    fn send_advanced_copy(&self) -> Result<(), ClipboardError>;
    fn send_basic_copy(&self) -> Result<(), ClipboardError>;
}

pub struct ArboardClipboard {
    inner: arboard::Clipboard,
}

impl ArboardClipboard {
    pub fn new() -> Result<Self, ClipboardError> {
        let inner = arboard::Clipboard::new()
            .map_err(|err| ClipboardError::Unavailable(err.to_string()))?;
        Ok(Self { inner })
    }
}

impl ClipboardAccess for ArboardClipboard {
    fn get_text(&mut self) -> Result<Option<String>, ClipboardError> {
        match self.inner.get_text() {
            Ok(text) => Ok(Some(text)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(err) => Err(ClipboardError::Unavailable(err.to_string())),
        }
    }

    fn set_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.inner
            .set_text(text.to_string())
            .map_err(|err| ClipboardError::Unavailable(err.to_string()))
    }

    fn clear(&mut self) -> Result<(), ClipboardError> {
        self.inner
            .clear()
            .map_err(|err| ClipboardError::Unavailable(err.to_string()))
    }
}

#[cfg(windows)]
#[derive(Debug, Default)]
pub struct Win32CopyKeySender;

#[cfg(windows)]
impl Win32CopyKeySender {
    fn send_shortcut(
        keys: &[windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY],
    ) -> Result<(), ClipboardError> {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
            VK_LSHIFT, VK_MENU, VK_RSHIFT, VK_SHIFT,
        };

        fn key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: 0,
                        dwFlags: if key_up {
                            KEYEVENTF_KEYUP
                        } else {
                            Default::default()
                        },
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            }
        }

        // Release any held trigger modifiers (e.g. Shift from Ctrl+Shift+D) before sending copy.
        let mut inputs = vec![
            key_input(VK_SHIFT, true),
            key_input(VK_LSHIFT, true),
            key_input(VK_RSHIFT, true),
            key_input(VK_MENU, true),
        ];

        for &vk in keys {
            inputs.push(key_input(vk, false));
        }
        for &vk in keys.iter().rev() {
            inputs.push(key_input(vk, true));
        }

        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent == 0 {
            return Err(ClipboardError::SendInput(
                "SendInput returned 0 events".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(windows)]
impl CopyKeySender for Win32CopyKeySender {
    fn send_advanced_copy(&self) -> Result<(), ClipboardError> {
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_CONTROL, VK_MENU};
        Self::send_shortcut(&[VK_CONTROL, VK_MENU, VK_C])
    }

    fn send_basic_copy(&self) -> Result<(), ClipboardError> {
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_CONTROL};
        Self::send_shortcut(&[VK_CONTROL, VK_C])
    }
}

#[cfg(not(windows))]
#[derive(Debug, Default)]
pub struct NoopCopyKeySender;

#[cfg(not(windows))]
impl CopyKeySender for NoopCopyKeySender {
    fn send_advanced_copy(&self) -> Result<(), ClipboardError> {
        Err(ClipboardError::SendInput(
            "clipboard copy shortcut synthesis is only implemented on Windows in v0.1".to_string(),
        ))
    }

    fn send_basic_copy(&self) -> Result<(), ClipboardError> {
        Err(ClipboardError::SendInput(
            "clipboard copy shortcut synthesis is only implemented on Windows in v0.1".to_string(),
        ))
    }
}

struct ClipboardRestoreGuard<'a, C: ClipboardAccess> {
    clipboard: &'a mut C,
    previous_text: Option<String>,
    restore_delay: Duration,
}

impl<C: ClipboardAccess> Drop for ClipboardRestoreGuard<'_, C> {
    fn drop(&mut self) {
        if !self.restore_delay.is_zero() {
            thread::sleep(self.restore_delay);
        }
        let result = match &self.previous_text {
            Some(original) => self.clipboard.set_text(original),
            None => self.clipboard.clear(),
        };
        if let Err(err) = result {
            tracing::warn!("failed to restore previous clipboard contents: {err}");
        }
    }
}

fn poll_for_clipboard_change<C: ClipboardAccess>(
    clipboard: &mut C,
    sentinel: &str,
    config: CaptureConfig,
) -> Option<String> {
    let deadline = Instant::now() + config.timeout;

    loop {
        if let Ok(Some(current)) = clipboard.get_text() {
            if current != sentinel && !current.is_empty() {
                return Some(current);
            }
        }

        if Instant::now() >= deadline {
            return None;
        }

        thread::sleep(config.poll_interval);
    }
}

/// Captures a PoE 2 item via `Ctrl+Alt+C` with a single `Ctrl+C` fallback, always restoring the clipboard.
pub fn capture_item_text_with_config<C: ClipboardAccess, S: CopyKeySender>(
    clipboard: &mut C,
    sender: &S,
    config: CaptureConfig,
) -> Result<String, CaptureError> {
    let previous_text = clipboard.get_text().unwrap_or(None);
    let sentinel = format!(
        "{SENTINEL_PREFIX}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );

    let guard = ClipboardRestoreGuard {
        clipboard,
        previous_text,
        restore_delay: config.restore_delay,
    };

    guard
        .clipboard
        .set_text(&sentinel)
        .map_err(CaptureError::Clipboard)?;

    sender
        .send_advanced_copy()
        .map_err(CaptureError::Clipboard)?;

    let first_attempt = poll_for_clipboard_change(guard.clipboard, &sentinel, config);
    if let Some(ref text) = first_attempt {
        if text.contains(ITEM_CLASS_HEADER) {
            return Ok(text.clone());
        }
    }

    // Retry once with standard Ctrl+C when Ctrl+Alt+C did not return a PoE 2 item.
    guard
        .clipboard
        .set_text(&sentinel)
        .map_err(CaptureError::Clipboard)?;

    sender.send_basic_copy().map_err(CaptureError::Clipboard)?;

    let second_attempt = poll_for_clipboard_change(guard.clipboard, &sentinel, config);
    match second_attempt.or(first_attempt) {
        Some(text) if text.contains(ITEM_CLASS_HEADER) => Ok(text),
        Some(_) => Err(CaptureError::Parse(ParseError::NotAnItem)),
        None => Err(CaptureError::Parse(ParseError::NoItemUnderCursor)),
    }
}

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error(transparent)]
    Clipboard(#[from] ClipboardError),
    #[error(transparent)]
    Parse(#[from] ParseError),
}

pub fn capture_platform_item_text() -> Result<String, CaptureError> {
    let mut clipboard = ArboardClipboard::new()?;
    #[cfg(windows)]
    let sender = Win32CopyKeySender;
    #[cfg(not(windows))]
    let sender = NoopCopyKeySender;

    capture_item_text_with_config(&mut clipboard, &sender, CaptureConfig::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    const SAMPLE_ITEM: &str = "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n";

    #[derive(Clone)]
    struct MockClipboard {
        text: Rc<RefCell<Option<String>>>,
    }

    impl MockClipboard {
        fn with_text(initial: Option<&str>) -> Self {
            Self {
                text: Rc::new(RefCell::new(initial.map(str::to_string))),
            }
        }

        fn current(&self) -> Option<String> {
            self.text.borrow().clone()
        }
    }

    impl ClipboardAccess for MockClipboard {
        fn get_text(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.text.borrow().clone())
        }

        fn set_text(&mut self, text: &str) -> Result<(), ClipboardError> {
            *self.text.borrow_mut() = Some(text.to_string());
            Ok(())
        }

        fn clear(&mut self) -> Result<(), ClipboardError> {
            *self.text.borrow_mut() = None;
            Ok(())
        }
    }

    struct MockSender {
        clipboard: MockClipboard,
        advanced_output: Option<String>,
        basic_output: Option<String>,
    }

    impl CopyKeySender for MockSender {
        fn send_advanced_copy(&self) -> Result<(), ClipboardError> {
            if let Some(ref output) = self.advanced_output {
                *self.clipboard.text.borrow_mut() = Some(output.clone());
            }
            Ok(())
        }

        fn send_basic_copy(&self) -> Result<(), ClipboardError> {
            if let Some(ref output) = self.basic_output {
                *self.clipboard.text.borrow_mut() = Some(output.clone());
            }
            Ok(())
        }
    }

    fn fast_config() -> CaptureConfig {
        CaptureConfig {
            poll_interval: Duration::from_millis(1),
            timeout: Duration::from_millis(5),
            restore_delay: Duration::ZERO,
        }
    }

    #[test]
    fn captures_via_ctrl_alt_c_and_restores_previous_clipboard() {
        let mut clipboard = MockClipboard::with_text(Some("hello world"));
        let sender = MockSender {
            clipboard: clipboard.clone(),
            advanced_output: Some(SAMPLE_ITEM.to_string()),
            basic_output: None,
        };

        let captured = capture_item_text_with_config(&mut clipboard, &sender, fast_config())
            .expect("capture item");
        assert_eq!(captured, SAMPLE_ITEM);
        assert_eq!(clipboard.current().as_deref(), Some("hello world"));
    }

    #[test]
    fn falls_back_to_ctrl_c_and_restores_previous_clipboard() {
        let mut clipboard = MockClipboard::with_text(Some("keep me"));
        let sender = MockSender {
            clipboard: clipboard.clone(),
            advanced_output: None,
            basic_output: Some(SAMPLE_ITEM.to_string()),
        };

        let captured = capture_item_text_with_config(&mut clipboard, &sender, fast_config())
            .expect("fallback capture");
        assert_eq!(captured, SAMPLE_ITEM);
        assert_eq!(clipboard.current().as_deref(), Some("keep me"));
    }

    #[test]
    fn returns_no_item_under_cursor_on_timeout_and_restores_clipboard() {
        let mut clipboard = MockClipboard::with_text(Some("hello world"));
        let sender = MockSender {
            clipboard: clipboard.clone(),
            advanced_output: None,
            basic_output: None,
        };

        let err = capture_item_text_with_config(&mut clipboard, &sender, fast_config())
            .expect_err("timeout should error");
        assert!(matches!(
            err,
            CaptureError::Parse(ParseError::NoItemUnderCursor)
        ));
        assert_eq!(clipboard.current().as_deref(), Some("hello world"));
    }

    #[test]
    fn returns_not_an_item_for_non_poe_clipboard_text_and_restores_original() {
        let mut clipboard = MockClipboard::with_text(Some("original"));
        let sender = MockSender {
            clipboard: clipboard.clone(),
            advanced_output: Some("just random copied text".to_string()),
            basic_output: None,
        };

        let err = capture_item_text_with_config(&mut clipboard, &sender, fast_config())
            .expect_err("non-item should error");
        assert!(matches!(err, CaptureError::Parse(ParseError::NotAnItem)));
        assert_eq!(clipboard.current().as_deref(), Some("original"));
    }

    #[test]
    fn clears_sentinel_when_clipboard_was_initially_empty() {
        let mut clipboard = MockClipboard::with_text(None);
        let sender = MockSender {
            clipboard: clipboard.clone(),
            advanced_output: None,
            basic_output: None,
        };

        let _ = capture_item_text_with_config(&mut clipboard, &sender, fast_config());
        assert_eq!(clipboard.current(), None);
    }
}
