use serde::Serialize;
use xray_level::LevelSndStaticWindow;

/// Static sound window in milliseconds (`SStaticSound`).
///
/// Both ends zero mean the default: active all day, played at full length, or looped without pause.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSoundWindow {
  pub from: u32,
  pub to: u32,
}

impl From<&LevelSndStaticWindow> for LevelSoundWindow {
  fn from(window: &LevelSndStaticWindow) -> Self {
    Self {
      from: window.from,
      to: window.to,
    }
  }
}
