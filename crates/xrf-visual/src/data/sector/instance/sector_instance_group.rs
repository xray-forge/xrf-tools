use crate::data::sector::instance::sector_progressive::SectorProgressive;
use crate::data::sector::sector_geometry::SectorGeometry;
use crate::data::sector::sector_surface::SectorSurface;
use crate::data::visual::geometry::visual_section::VisualSection;

/// Mesh that a sector draws many times, packed once with its placements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectorInstanceGroup {
  pub surface: SectorSurface,
  /// Drawables of the group, as indices into the level's visuals.
  pub drawables: Vec<u32>,
  /// Mesh in its own space, with indices counted from its own first vertex.
  pub geometry: SectorGeometry,
  pub instance_count: u32,
  /// Sixteen floats per instance: its matrix as the engine stores it.
  pub transforms: VisualSection,
  /// Two floats per instance: the scale, then the offset, of its vertices' hemisphere term.
  pub hemi: VisualSection,
  /// One `i32` per instance: the sector's impostor of its clump, or [`Self::NO_IMPOSTOR`]. Absent when no instance has
  /// an impostor.
  pub impostors: Option<VisualSection>,
  /// Detail bands of a progressive tree; absent for a mesh with one detail level, which draws all its indices.
  pub progressive: Option<SectorProgressive>,
}

impl SectorInstanceGroup {
  /// Floats per instance transform.
  pub const FLOATS_PER_INSTANCE: usize = 16;

  /// Hemisphere floats per instance.
  pub const HEMI_FLOATS_PER_INSTANCE: usize = 2;

  /// Impostor index of an instance that no `MT_LOD` visual covers.
  pub const NO_IMPOSTOR: i32 = -1;
}
