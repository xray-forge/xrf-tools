use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Level of detail of static geometry: the engine's screen area thresholds, in pixels of a 90 degree lens.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLodSettings {
  /// Whether distant trees are drawn as impostors.
  pub is_impostors: bool,
  /// `r__geometry_lod`: a higher value lowers every threshold, so full detail is kept to a greater distance.
  #[setting(min = 0.1, max = 2)]
  pub geometry_lod: f32,
  /// `r_ssaLOD_A`: a clump of trees draws its impostor below this size.
  #[setting(min = 16, max = 96)]
  pub ssa_a: f32,
  /// `r_ssaLOD_B`: a clump of trees draws its trees above this size.
  #[setting(min = 16, max = 64)]
  pub ssa_b: f32,
  /// `r_ssaDISCARD`: an instanced object smaller than this on screen is not drawn.
  #[setting(min = 1, max = 10)]
  pub ssa_discard: f32,
  /// `r_ssaGLOD_start`: a progressive mesh draws at full detail above this size.
  #[setting(min = 128, max = 512)]
  pub ssa_glod_start: f32,
  /// `r_ssaGLOD_end`: a progressive mesh draws at its coarsest below this size.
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
