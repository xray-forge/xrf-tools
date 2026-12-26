use serde::{Deserialize, Serialize};

/// Reason a compiler shader was chosen among those that fit a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelCompilerShaderReason {
  /// Library objects pair the engine shader with it most often.
  Paired,
  /// No library object pairs the engine shader with one that fits, and GSC's objects use this one most for the
  /// evidence.
  CommonestFit,
  /// First one in `shaders_xrlc.xr` that fits.
  FirstFit,
  /// None fits, so the editor's `default` is used.
  NoFit,
}
