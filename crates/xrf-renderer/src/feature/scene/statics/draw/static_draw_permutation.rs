use xrf_renderer_contract::VertexLayout;
use xrf_renderer_core::ShaderPermutation;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// Permutation of the static scene's surface pipelines: a shadow map's, which leaves out surfaces that cast none, or
/// one with the inspections' code, for one batch.
///
/// A batch's pipeline keeps only its material type's shading, which the other types' compile out, and drops each path
/// none of its surfaces can take (`HAS_*`).
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct StaticDrawPermutation {
  pub is_shadow_draw: bool,
  pub is_inspected: bool,
  pub is_terrain_draw: bool,
  /// Whether its surfaces may march a height map.
  pub has_parallax: bool,
  /// Whether its surfaces may be lit as foliage.
  pub has_foliage: bool,
  /// Whether its surfaces may read a hemisphere lightmap.
  pub has_hemi: bool,
  /// Whether its surfaces may emit light.
  pub has_emission: bool,
}

impl StaticDrawPermutation {
  /// Module of its pipelines.
  pub(crate) const MODULE: &'static str = "static/gbuffer";

  /// Defaults of the module itself, as built without a permutation: every path and the inspections' code. A pipeline
  /// sets its frame's switches over them, and [`Self::with_batch`] narrows the paths.
  pub(crate) const DEFAULT: Self = Self {
    is_shadow_draw: false,
    is_inspected: true,
    is_terrain_draw: false,
    has_parallax: true,
    has_foliage: true,
    has_hemi: true,
    has_emission: true,
  };

  /// Returns this permutation for `batch`: its material type's shading, without the paths none of its surfaces can
  /// take.
  pub(crate) fn with_batch(self, batch: StaticBatch) -> Self {
    Self {
      is_terrain_draw: batch.material_type == StaticMaterialType::Terrain,
      has_parallax: batch.material_type == StaticMaterialType::Parallax,
      has_foliage: batch.material_type == StaticMaterialType::Foliage,
      // A spawned model's parts bind no lightmap.
      has_hemi: batch.layout != VertexLayout::Model,
      // Terrain and parallax surfaces come from described blenders, which give a surface no emission.
      has_emission: matches!(
        batch.material_type,
        StaticMaterialType::Standard | StaticMaterialType::Foliage
      ),
      ..self
    }
  }
}
