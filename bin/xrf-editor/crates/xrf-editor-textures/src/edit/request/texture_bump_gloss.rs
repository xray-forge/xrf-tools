use serde::{Deserialize, Serialize};
use xrf_editor_core::TauriResult;
use xrf_image::ImageFileReader;
use xrf_texture::GenerateBumpGloss;

/// Gloss source of a generated bump pair.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum TextureBumpGloss {
  /// Alpha of the height map, as in the SDK's bump source.
  HeightAlpha,
  /// One level for the whole surface, from 0 to 1.
  Constant { level: f32 },
  /// Path of a gloss mask, averaged across its colour channels.
  Mask { path: String },
}

impl TextureBumpGloss {
  /// Resolves the gloss for the generator, reading a mask from disk.
  ///
  /// # Errors
  ///
  /// Returns an error for a constant outside 0 to 1, or a mask that cannot be read.
  pub(crate) fn to_gloss(&self) -> TauriResult<GenerateBumpGloss> {
    match self {
      Self::HeightAlpha => Ok(GenerateBumpGloss::HeightAlpha),
      Self::Constant { level } if (0.0..=1.0).contains(level) => Ok(GenerateBumpGloss::Constant(*level)),
      Self::Constant { level } => Err(format!(
        "Gloss level {level} is outside the 0 to 1 range a gloss is measured in"
      )),
      Self::Mask { path } => Ok(GenerateBumpGloss::Mask(ImageFileReader::read_rgba(path)?)),
    }
  }
}
