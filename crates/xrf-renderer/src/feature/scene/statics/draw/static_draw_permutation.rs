use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::ShaderPermutation;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// How the static scene's surfaces are drawn: into a shadow's map, which leaves out the surfaces casting none, with the
/// inspections' code compiled in, and by one batch, whose pipeline compiles in its material type's shading alone where
/// every other type's compiles it out, and compiles out each path none of its surfaces can take (`HAS_*`).
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct StaticDrawPermutation {
  pub is_shadow_draw: bool,
  pub is_inspected: bool,
  pub is_terrain_draw: bool,
  /// Whether its surfaces may march their height.
  pub has_parallax: bool,
  /// Whether its surfaces may be lit as foliage.
  pub has_foliage: bool,
  /// Whether its surfaces may read a hemisphere lightmap.
  pub has_hemi: bool,
  /// Whether its surfaces may light themselves.
  pub has_emission: bool,
}

impl StaticDrawPermutation {
  /// The module whose pipelines it makes.
  pub(crate) const MODULE: &'static str = "static/gbuffer";

  /// The module's own defaults, which a module built without a permutation takes: every path kept, the inspections'
  /// code with them. What a pipeline sets its frame's switches over, its batch's paths narrowed by
  /// [`Self::with_batch`].
  pub(crate) const DEFAULT: Self = Self {
    is_shadow_draw: false,
    is_inspected: true,
    is_terrain_draw: false,
    has_parallax: true,
    has_foliage: true,
    has_hemi: true,
    has_emission: true,
  };

  /// The same permutation for `batch`'s draws: its material type's shading, without the paths none of its surfaces can
  /// take.
  pub(crate) fn with_batch(self, batch: StaticBatch) -> Self {
    Self {
      is_terrain_draw: batch.material_type == StaticMaterialType::Terrain,
      has_parallax: batch.material_type == StaticMaterialType::Parallax,
      // Only a tree's swaying branches are lit as foliage, and they are always cut out.
      has_foliage: batch.layout == StaticLayout::Tree && batch.class == StaticClass::CutOut,
      // A spawned model's parts bind no lightmap.
      has_hemi: batch.layout != StaticLayout::Model,
      // A terrain and a parallax surface are described blenders', which give no surface emission.
      has_emission: batch.material_type == StaticMaterialType::Standard,
      ..self
    }
  }
}
