use std::sync::Arc;

use xrf_material::Material;

use crate::model::sector::impostor::static_sector_impostor::StaticSectorImpostor;
use crate::model::sector::impostor::static_sector_impostor_surface::StaticSectorImpostorSurface;
use crate::model::sector::static_sector_mesh::StaticSectorMesh;
use crate::model::sector::static_sector_section::StaticSectorSection;
use crate::model::static_geometry_words::StaticGeometryWords;

/// Part of a level that is streamed as one, packed for the static scene on a loader thread.
#[derive(Clone, Debug, Default)]
pub struct StaticSector {
  /// Index of the sector in its level.
  pub sector: u32,
  /// Materials that its surfaces name by index, the same list for every sector of a scene.
  pub materials: Arc<[Material]>,
  /// Geometry that stands in one place, in the baked layout, drawn section by section.
  pub baked: StaticGeometryWords,
  pub sections: Vec<StaticSectorSection>,
  /// Meshes that stand in many places.
  pub meshes: Vec<StaticSectorMesh>,
  /// Flat pictures that stand in for distant places of the meshes.
  pub impostors: Vec<StaticSectorImpostor>,
  pub impostor_surfaces: Vec<StaticSectorImpostorSurface>,
}

impl StaticSector {
  /// Returns the size of its geometry in bytes, by which the sectors being loaded are weighed.
  pub fn get_bytes(&self) -> u64 {
    self.baked.get_bytes() + self.meshes.iter().map(|mesh| mesh.geometry.get_bytes()).sum::<u64>()
  }
}
