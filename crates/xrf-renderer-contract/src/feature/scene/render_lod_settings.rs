use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Level of detail of static geometry: screen area thresholds, in pixels of a 90 degree lens.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLodSettings {
  /// Whether distant trees are drawn as impostors.
  pub is_impostors: bool,
  /// Distance to which full detail is kept; a higher value keeps it farther by lowering every screen size threshold.
  #[setting(min = 0.1, max = 2)]
  pub geometry_lod: f32,
  /// Screen size below which a clump of trees draws its impostor.
  #[setting(min = 16, max = 96)]
  pub ssa_a: f32,
  /// Screen size above which a clump of trees draws its trees.
  #[setting(min = 16, max = 64)]
  pub ssa_b: f32,
  /// Screen size below which an instanced object is not drawn.
  #[setting(min = 1, max = 10)]
  pub ssa_discard: f32,
  /// Screen size above which a progressive mesh is drawn at full detail.
  #[setting(min = 128, max = 512)]
  pub ssa_glod_start: f32,
  /// Screen size below which a progressive mesh is drawn at its coarsest.
  #[setting(min = 16, max = 96)]
  pub ssa_glod_end: f32,
}

impl Default for RenderLodSettings {
  /// Returns the default thresholds.
  fn default() -> Self {
    Self {
      is_impostors: true,
      geometry_lod: 0.75,
      ssa_a: 64.0,
      ssa_b: 48.0,
      ssa_discard: 3.5,
      ssa_glod_start: 256.0,
      ssa_glod_end: 64.0,
    }
  }
}
