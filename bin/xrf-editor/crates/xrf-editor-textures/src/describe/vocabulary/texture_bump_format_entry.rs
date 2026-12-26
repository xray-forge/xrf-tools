use serde::Serialize;
use xrf_texture::GenerateBumpFormat;

/// Format a bump pair can be generated in, with its renderer support.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureBumpFormatEntry {
  pub format: GenerateBumpFormat,
  /// Format name with the SDK's DXT name.
  pub label: String,
  /// Support of a pair in this format across the renderers, as a sentence for a badge.
  pub support_summary: String,
  /// Whether any renderer is known to refuse the pair.
  pub is_refused_anywhere: bool,
}

impl TextureBumpFormatEntry {
  /// Returns every format a pair can be generated in, the SDK's own first.
  pub(crate) fn of_all() -> Vec<Self> {
    GenerateBumpFormat::ALL
      .into_iter()
      .map(|format| Self {
        format,
        label: format.to_candidate().label().to_owned(),
        support_summary: format.to_candidate().support_summary(),
        is_refused_anywhere: format.to_candidate().is_refused_anywhere(),
      })
      .collect()
  }
}
