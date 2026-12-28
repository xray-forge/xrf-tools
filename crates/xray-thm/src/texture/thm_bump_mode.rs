use serde::{Deserialize, Serialize};

/// Use of a descriptor's bump pair by the renderer, `STextureParams::ETBumpMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub enum ThmBumpMode {
  /// `tbmResereved`, the pre-`Autogen` value the SDK reads as [`Self::None`].
  Reserved,
  None,
  Use,
  UseParallax,
  /// Value the SDK has no name for, kept to write it back unchanged.
  Unknown(u32),
}

impl ThmBumpMode {
  /// Modes an editor offers, leaving out the reserved one.
  pub const NAMED: [Self; 3] = [Self::None, Self::Use, Self::UseParallax];

  /// Returns whether the engine tries to resolve the declared name as a bump texture.
  pub const fn is_used(self) -> bool {
    matches!(self, Self::Use | Self::UseParallax)
  }

  /// Returns the editor's token for the mode, `tbmode_token` (`ETextureParams.cpp`), or the number of an unnamed one.
  pub fn label(self) -> String {
    match self {
      Self::Reserved => String::from("Reserved"),
      Self::None => String::from("None"),
      Self::Use => String::from("Use"),
      Self::UseParallax => String::from("Use parallax"),
      Self::Unknown(raw) => raw.to_string(),
    }
  }
}

impl Default for ThmBumpMode {
  /// Returns `tbmNone`, as `STextureParams::STextureParams` sets (`ETextureParams.h:119`).
  fn default() -> Self {
    Self::None
  }
}

impl From<u32> for ThmBumpMode {
  fn from(raw: u32) -> Self {
    match raw {
      0 => Self::Reserved,
      1 => Self::None,
      2 => Self::Use,
      3 => Self::UseParallax,
      raw => Self::Unknown(raw),
    }
  }
}

impl From<ThmBumpMode> for u32 {
  fn from(mode: ThmBumpMode) -> Self {
    match mode {
      ThmBumpMode::Reserved => 0,
      ThmBumpMode::None => 1,
      ThmBumpMode::Use => 2,
      ThmBumpMode::UseParallax => 3,
      ThmBumpMode::Unknown(raw) => raw,
    }
  }
}
