use serde::Serialize;
use xray_thm::ThmBumpMode;

/// Bump shader family a declaration selects: `STextureParams::ETBumpMode` without its two values for no bump
/// (`ETextureParams.h`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayBumpMode {
  Use,
  Parallax,
}

impl XrayBumpMode {
  /// Returns the mode of a chunk value, or `None` for the values that declare no bump.
  pub fn of(mode: ThmBumpMode) -> Option<Self> {
    match mode {
      ThmBumpMode::Use => Some(Self::Use),
      ThmBumpMode::UseParallax => Some(Self::Parallax),
      _ => None,
    }
  }
}
