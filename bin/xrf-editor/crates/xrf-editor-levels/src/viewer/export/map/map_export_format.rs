use serde::Deserialize;
use xrf_level_map_renderer::{LevelMapDdsSettings, LevelMapFormat};

/// Level map export format: a PNG, an uncompressed TGA as `CDemoRecord` writes, a DDS as the game loads maps, or an SVG
/// of the annotations alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum MapExportFormat {
  Png,
  Tga,
  Svg,
  Dds(LevelMapDdsSettings),
}

impl MapExportFormat {
  /// Returns the format as a picture's, or `None` for an SVG.
  pub(crate) fn to_picture_format(self) -> Option<LevelMapFormat> {
    match self {
      Self::Png => Some(LevelMapFormat::Png),
      Self::Tga => Some(LevelMapFormat::Tga),
      Self::Svg => None,
      Self::Dds(settings) => Some(LevelMapFormat::Dds(settings)),
    }
  }
}
