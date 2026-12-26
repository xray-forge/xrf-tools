use serde::{Deserialize, Serialize};
use xrf_dds::Quality;

/// Encoder effort, which trades time for fidelity.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextureEncodingQuality {
  Fast,
  Normal,
  /// Default, because it is cheap for every format but BC7.
  #[default]
  Slow,
}

impl TextureEncodingQuality {
  pub const fn to_quality(self) -> Quality {
    match self {
      Self::Fast => Quality::Fast,
      Self::Normal => Quality::Normal,
      Self::Slow => Quality::Slow,
    }
  }
}
