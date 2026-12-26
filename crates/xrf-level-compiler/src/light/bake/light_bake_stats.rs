use serde::{Deserialize, Serialize};

/// Statistics of a light bake.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightBakeStats {
  /// Number of lightmap charts.
  pub charts: usize,
  /// Number of lightmap pages, each written as `lmap#N_1` and `lmap#N_2`.
  pub lightmaps: u32,
  /// Number of implicitly lit textures, each written as `<texture>.dds` and `<texture>_lm.dds`.
  pub implicit_maps: usize,
}
