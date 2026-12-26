use serde::Serialize;

use crate::data::sector::impostor::sector_impostor_group::SectorImpostorGroup;
use crate::data::visual::geometry::visual_section::VisualSection;

/// Impostors of a sector's `MT_LOD` visuals, in renderer space.
///
/// The engine draws one in place of a distant clump of trees. Each has eight facets facing eight sides.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorImpostors {
  /// Runs of impostors that share a surface, in impostor order.
  pub groups: Vec<SectorImpostorGroup>,
  /// Four floats per impostor: the centre and radius of its visual's sphere.
  pub spheres: VisualSection,
  /// One float per impostor: `FLOD::lod_factor`, which scales the screen area of its sphere.
  pub factors: VisualSection,
  /// Eight floats per corner, 32 corners per impostor, facet by facet: the position, the atlas `u` and `v`, the
  /// hemisphere and sun terms in `[0, 1]`, then padding.
  pub corners: VisualSection,
  /// Four floats per facet: its normal, then padding.
  pub normals: VisualSection,
}

impl SectorImpostors {
  /// Corners per impostor: eight facets of four.
  pub const CORNERS: usize = 32;

  /// Floats per corner.
  pub const FLOATS_PER_CORNER: usize = 8;
}
