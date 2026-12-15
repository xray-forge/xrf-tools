use xrf_game_platform::{PlatformMouseButton, PlatformScancode};

use crate::input::game_key_names::GameKeyNames;

/// A key or mouse button an action binds to, as X-Ray binds both by one key code (`xr_level_controller.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GameInputKey {
  Key(PlatformScancode),
  Mouse(PlatformMouseButton),
}

impl GameInputKey {
  /// Parses a key name: X-Ray's mouse buttons (`mouse1` left, `mouse2` right, `mouse3` middle, `mouse4` and `mouse5`
  /// the side buttons), SDL's key names (`Left Shift`) or X-Ray's (`kLSHIFT`).
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    let name: &str = name.trim();
    let button: Option<PlatformMouseButton> = match name {
      "mouse1" => Some(PlatformMouseButton::Left),
      "mouse2" => Some(PlatformMouseButton::Right),
      "mouse3" => Some(PlatformMouseButton::Middle),
      "mouse4" => Some(PlatformMouseButton::Back),
      "mouse5" => Some(PlatformMouseButton::Forward),
      _ => None,
    };

    button.map(Self::Mouse).or_else(|| {
      PlatformScancode::from_name(name)
        .or_else(|| GameKeyNames::to_sdl(name).and_then(|sdl| PlatformScancode::from_name(&sdl)))
        .map(Self::Key)
    })
  }
}
