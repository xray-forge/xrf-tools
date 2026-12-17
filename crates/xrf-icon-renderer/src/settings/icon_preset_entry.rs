use serde::Serialize;
use xrf_renderer_contract::RenderObjectLook;

use crate::settings::IconPreset;

/// Preset table row: what every view calls a preset, and the look it starts from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPresetEntry {
  pub preset: IconPreset,
  pub label: &'static str,
  pub look: RenderObjectLook,
}

impl IconPresetEntry {
  /// Every preset, in the order they are offered.
  pub fn list_all() -> Vec<Self> {
    IconPreset::ALL
      .into_iter()
      .map(|preset| Self {
        preset,
        label: preset.get_label(),
        look: preset.get_look(),
      })
      .collect()
  }
}
