use serde::Serialize;
use xrf_renderer_contract::RenderObjectLook;

use crate::settings::IconPreset;

/// Preset with its name, label and look.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPresetEntry {
  pub preset: IconPreset,
  pub label: &'static str,
  pub look: RenderObjectLook,
}

impl IconPresetEntry {
  /// Returns every preset, in the order offered.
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
