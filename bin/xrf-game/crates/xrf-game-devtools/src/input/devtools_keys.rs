use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::input::devtools_key::DevtoolsKey;

/// Tools' keys by physical position (USB HID usage, as SDL scancodes), read before anything else takes input.
pub struct DevtoolsKeys;

impl DevtoolsKeys {
  /// Console toggle: the key left of `1`, as X-Ray's console key.
  pub const CONSOLE: PlatformScancode = PlatformScancode::GRAVE;

  /// Characters the console key types, which arrive as text beside the key and are never typed into the console.
  pub const CONSOLE_TEXT: &'static [char] = &['`', '~'];

  /// Tools mode toggle: F10.
  pub const TOOLS: PlatformScancode = PlatformScancode::F10;

  /// Returns the tools' key that `event` presses; `None` for a repeat, a release or any other event.
  pub fn find_press(event: &PlatformEvent) -> Option<DevtoolsKey> {
    match event.kind {
      PlatformEventKind::Key {
        scancode,
        is_down: true,
        is_repeat: false,
      } => Self::find(scancode),
      _ => None,
    }
  }

  /// Returns whether `event` presses, repeats or releases one of the tools' keys, which the game never receives.
  pub fn is_own(event: &PlatformEvent) -> bool {
    matches!(event.kind, PlatformEventKind::Key { scancode, .. } if Self::find(scancode).is_some())
  }

  /// Returns the tools' key at `scancode`.
  fn find(scancode: PlatformScancode) -> Option<DevtoolsKey> {
    match scancode {
      Self::CONSOLE => Some(DevtoolsKey::Console),
      Self::TOOLS => Some(DevtoolsKey::Tools),
      _ => None,
    }
  }
}
