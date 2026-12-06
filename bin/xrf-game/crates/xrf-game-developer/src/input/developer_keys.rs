use xrf_game_platform::PlatformScancode;

/// Developer layer keys by physical position (USB HID usage, as SDL scancodes).
pub(crate) struct DeveloperKeys;

impl DeveloperKeys {
  /// Console toggle: the key left of `1`, as X-Ray's console key.
  pub(crate) const CONSOLE: PlatformScancode = PlatformScancode::GRAVE;

  /// Closes the open console, as in X-Ray, else leaves tools mode.
  pub(crate) const CLOSE: PlatformScancode = PlatformScancode::ESCAPE;

  /// Tools mode toggle: F10, OpenXRay's editor key (`kEDITOR`).
  pub(crate) const TOOLS: PlatformScancode = PlatformScancode::F10;

  /// Pause toggle: Pause/Break, X-Ray's default `kPAUSE`.
  pub(crate) const PAUSE: PlatformScancode = PlatformScancode::PAUSE;

  /// Returns the modifier a scancode holds, either side alike; Control is also egui's command key outside macOS.
  pub(crate) fn get_modifier(scancode: PlatformScancode) -> Option<egui::Modifiers> {
    Some(match scancode {
      PlatformScancode::LEFT_CONTROL | PlatformScancode::RIGHT_CONTROL => {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
      }
      PlatformScancode::LEFT_SHIFT | PlatformScancode::RIGHT_SHIFT => egui::Modifiers::SHIFT,
      PlatformScancode::LEFT_ALT | PlatformScancode::RIGHT_ALT => egui::Modifiers::ALT,
      _ => return None,
    })
  }

  /// Returns the egui key for a scancode used by text editing, navigation or the console filter.
  pub(crate) fn get_key(scancode: PlatformScancode) -> Option<egui::Key> {
    Some(match scancode.0 {
      4 => egui::Key::A,
      6 => egui::Key::C,
      9 => egui::Key::F,
      15 => egui::Key::L,
      18 => egui::Key::O,
      25 => egui::Key::V,
      27 => egui::Key::X,
      29 => egui::Key::Z,
      40 => egui::Key::Enter,
      41 => egui::Key::Escape,
      42 => egui::Key::Backspace,
      43 => egui::Key::Tab,
      74 => egui::Key::Home,
      75 => egui::Key::PageUp,
      76 => egui::Key::Delete,
      77 => egui::Key::End,
      78 => egui::Key::PageDown,
      79 => egui::Key::ArrowRight,
      80 => egui::Key::ArrowLeft,
      81 => egui::Key::ArrowDown,
      82 => egui::Key::ArrowUp,
      _ => return None,
    })
  }
}
