use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Texture quality: the most texels a texture keeps on its longer side.
///
/// A larger texture is loaded from the first of its own mips that fits. One spread over a whole level, such as a
/// lightmap, or packing many pictures, such as a sprite sheet, is always kept whole.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTextureQuality {
  /// At most 512 texels a side.
  Low,
  /// At most 1024 texels a side.
  Medium,
  /// At most 2048 texels a side.
  High,
  /// Textures as they are stored.
  #[default]
  Full,
}

impl RenderTextureQuality {
  /// Returns the most texels a texture keeps on its longer side, `u32::MAX` for no limit.
  pub fn get_max_size(self) -> u32 {
    match self {
      Self::Low => 512,
      Self::Medium => 1024,
      Self::High => 2048,
      Self::Full => u32::MAX,
    }
  }
}
