use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Resolution of a trace: half the frame's width and height, one ray for four pixels, or full.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTraceSize {
  /// Half the frame's width and height, one ray for four pixels.
  #[default]
  Half,
  /// The frame's full width and height.
  Full,
}

impl RenderTraceSize {
  /// Returns the frame's pixels for each traced pixel, along one side.
  pub const fn get_ratio(self) -> u32 {
    match self {
      Self::Half => 2,
      Self::Full => 1,
    }
  }
}
