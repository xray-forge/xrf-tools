use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::input::devtools_key::DevtoolsKey;

/// The tools' keys by physical position (USB HID usage, as SDL scancodes), read before anything else takes input.
pub struct DevtoolsKeys;

impl DevtoolsKeys {
  /// Console toggle: the key left of `1`, as X-Ray's console key.
  pub const CONSOLE: PlatformScancode = PlatformScancode::GRAVE;

  /// What the console key types, arriving as text with the key; it opens the console, never types into it.
  pub const CONSOLE_TEXT: &'static [char] = &['`', '~'];

  /// Tools mode toggle: F10, OpenXRay's editor key (`kEDITOR`).
  pub const TOOLS: PlatformScancode = PlatformScancode::F10;

  /// Pause toggle: Pause/Break, X-Ray's default `kPAUSE`.
  pub const PAUSE: PlatformScancode = PlatformScancode::PAUSE;

  /// Returns the tools' key `event` presses, or `None` for a repeat, a release or any other event.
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

  /// Returns whether `event` is one of the tools' keys, pressed, repeated or let go: always the tools', never the
  /// game's.
  pub fn is_own(event: &PlatformEvent) -> bool {
    matches!(event.kind, PlatformEventKind::Key { scancode, .. } if Self::find(scancode).is_some())
  }

  /// Returns the tools' key at `scancode`.
  fn find(scancode: PlatformScancode) -> Option<DevtoolsKey> {
    match scancode {
      Self::CONSOLE => Some(DevtoolsKey::Console),
      Self::TOOLS => Some(DevtoolsKey::Tools),
      Self::PAUSE => Some(DevtoolsKey::Pause),
      _ => None,
    }
  }
}
