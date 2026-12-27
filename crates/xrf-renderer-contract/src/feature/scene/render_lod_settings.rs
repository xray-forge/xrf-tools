use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Level of detail of static geometry: the engine's screen area thresholds, in pixels of a 90 degree lens.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLodSettings {
  /// Whether distant trees are drawn as impostors.
  pub is_impostors: bool,
  /// Distance to which full detail is kept; a higher value keeps it farther by lowering every screen size threshold
  /// (`r__geometry_lod`).
  #[setting(min = 0.1, max = 2)]
  pub geometry_lod: f32,
  /// Screen size below which a clump of trees draws its impostor (`r2_ssa_lod_a`).
  #[setting(min = 16, max = 96)]
  pub ssa_a: f32,
  /// Screen size above which a clump of trees draws its trees (`r2_ssa_lod_b`).
  #[setting(min = 16, max = 64)]
  pub ssa_b: f32,
  /// Screen size below which an instanced object is not drawn (`r__ssa_discard`).
  #[setting(min = 1, max = 10)]
  pub ssa_discard: f32,
  /// Screen size above which a progressive mesh is drawn at full detail (`r__ssa_glod_start`).
  #[setting(min = 128, max = 512)]
  pub ssa_glod_start: f32,
  /// Screen size below which a progressive mesh is drawn at its coarsest (`r__ssa_glod_end`).
  #[setting(min = 16, max = 96)]
  pub ssa_glod_end: f32,
}

impl Default for RenderLodSettings {
  /// Returns the engine's thresholds.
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
