use crate::data::sector::impostor::sector_impostors::SectorImpostors;
use crate::data::sector::instance::sector_instance_group::SectorInstanceGroup;
use crate::data::sector::sector_geometry::SectorGeometry;
use crate::data::sector::sector_section::SectorSection;
use crate::data::sector::sector_skip::SectorSkip;
use crate::data::visual::bounds::visual_bounds::VisualBounds;

/// Contents of a packed sector, without the buffer itself.
#[derive(Clone, Debug, PartialEq)]
pub struct SectorDescription {
  /// Index of the sector in the sectors chunk.
  pub sector: u32,
  /// Geometry baked in place, on one vertex array and drawn section by section.
  pub geometry: SectorGeometry,
  pub sections: Vec<SectorSection>,
  /// Meshes the sector draws many times, each packed once with its placements.
  pub instances: Vec<SectorInstanceGroup>,
  /// Impostors of distant clumps of trees; absent for a sector with no `MT_LOD` visual.
  pub impostors: Option<SectorImpostors>,
  /// Drawables that produced no geometry; empty for every level measured.
  pub skipped: Vec<SectorSkip>,
  /// Extent of the packed vertices; absent when nothing was packed.
  pub bounds: Option<VisualBounds>,
  pub buffer_length: u32,
}
