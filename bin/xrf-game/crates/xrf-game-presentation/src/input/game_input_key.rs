use xrf_game_platform::{PlatformMouseButton, PlatformScancode};

use crate::input::game_key_names::GameKeyNames;

/// Key or mouse button bound to an action, both of which X-Ray binds by one key code (`xr_level_controller.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GameInputKey {
  Key(PlatformScancode),
  Mouse(PlatformMouseButton),
}

impl GameInputKey {
  /// Parses an X-Ray mouse button (`mouse1` left, `mouse2` right, `mouse3` middle, `mouse4` and `mouse5` side), an SDL
  /// key name (`Left Shift`) or an X-Ray one (`kLSHIFT`).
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
        .or_else(|| GameKeyNames::find_sdl_name(name).and_then(|sdl| PlatformScancode::from_name(&sdl)))
        .map(Self::Key)
    })
  }
}
