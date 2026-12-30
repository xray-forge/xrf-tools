use serde::Serialize;

/// Bump shader family a declaration selects: `STextureParams::ETBumpMode` without its two values for no bump
/// (`ETextureParams.h`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayBumpMode {
  Use,
  Parallax,
}
