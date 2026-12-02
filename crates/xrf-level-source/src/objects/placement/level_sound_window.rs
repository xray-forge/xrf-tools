use serde::Serialize;
use xrf_level::LevelSndStaticWindow;

/// Static sound window in milliseconds, compared against a clock by `SStaticSound`. Both ends zero mean the default:
/// all day, full length, looped without pause.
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
