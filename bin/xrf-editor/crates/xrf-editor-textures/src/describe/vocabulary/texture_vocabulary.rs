use serde::Serialize;
use xray_thm::{ThmBumpMode, ThmFormat, ThmMaterial, ThmMipFilter, ThmTextureType};
use xrf_texture::GenerateBumpResult;

use crate::describe::vocabulary::{
  TextureBumpFormatEntry, TextureFlagEntry, TextureTypeChange, TextureVocabularyEntry,
};

/// Named values of the descriptor form's numeric fields.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureVocabulary {
  /// Texture types, which `LoadTHM` checks before reading anything else.
  pub texture_types: Vec<TextureVocabularyEntry>,
  pub formats: Vec<TextureVocabularyEntry>,
  /// Fifteen mip filters: fourteen kernels and `Advanced`, the SDK's own chain.
  pub mip_filters: Vec<TextureVocabularyEntry>,
  pub materials: Vec<TextureVocabularyEntry>,
  pub bump_modes: Vec<TextureVocabularyEntry>,
  /// Twelve bits the SDK names, in bit order. A flag word may carry other, unnamed bits.
  pub flags: Vec<TextureFlagEntry>,
  /// Changes each texture type makes to the other fields, as in the SDK's editor.
  pub type_changes: Vec<TextureTypeChange>,
  /// Bump mode that makes the engine bind a pair.
  pub bump_mode_use: u32,
  /// Mean gloss below which a generated bump shows almost no specular response.
  pub minimum_gloss_power: f32,
  /// Formats a bump pair can be generated in. A rebuild from the descriptor always writes DXT5.
  pub bump_formats: Vec<TextureBumpFormatEntry>,
}

impl TextureVocabulary {
  /// Builds the vocabulary, each list in the order of its enum's `NAMED`.
  pub(crate) fn describe() -> Self {
    Self {
      texture_types: TextureVocabularyEntry::of_all(ThmTextureType::NAMED, ThmTextureType::label),
      formats: TextureVocabularyEntry::of_all(ThmFormat::NAMED, ThmFormat::label),
      mip_filters: TextureVocabularyEntry::of_all(ThmMipFilter::NAMED, ThmMipFilter::label),
      materials: TextureVocabularyEntry::of_all(ThmMaterial::NAMED, ThmMaterial::label),
      bump_modes: TextureVocabularyEntry::of_all(ThmBumpMode::NAMED, ThmBumpMode::label),
      flags: TextureFlagEntry::of_all(),
      type_changes: TextureTypeChange::of_all(),
      bump_mode_use: ThmBumpMode::Use.into(),
      minimum_gloss_power: GenerateBumpResult::MINIMUM_GLOSS_POWER,
      bump_formats: TextureBumpFormatEntry::of_all(),
    }
  }
}
