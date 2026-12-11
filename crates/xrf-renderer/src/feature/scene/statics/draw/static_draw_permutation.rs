use xrf_renderer_core::ShaderPermutation;

use crate::scene::static_scene::draw::static_class::StaticClass;

/// How the static scene's surfaces are drawn: into a shadow's map, which leaves out the surfaces casting none, with the
/// inspections' code compiled in, and by a terrain's batch, whose pipeline compiles in the terrain's shading alone where
/// every other batch's compiles it out.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct StaticDrawPermutation {
  pub is_shadow_draw: bool,
  pub is_inspected: bool,
  pub is_terrain_draw: bool,
}

impl StaticDrawPermutation {
  /// The module whose pipelines it makes.
  pub(crate) const MODULE: &'static str = "static/gbuffer";

  /// The same permutation for a batch drawing surfaces of `class`.
  pub(crate) fn with_class(self, class: StaticClass) -> Self {
    Self {
      is_terrain_draw: class == StaticClass::Terrain,
      ..self
    }
  }
}
