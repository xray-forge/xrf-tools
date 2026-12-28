use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xrf_collections::BTreeMap;

use crate::collision::collision_material::CollisionMaterial;

/// Effect of each game material on a crashing actor, by the material id of the level's faces.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct CollisionMaterials {
  materials: BTreeMap<u16, CollisionMaterial>,
}

impl CollisionMaterials {
  /// Reads every material of `materials`.
  pub fn of_materials(materials: &GameMtlFile) -> Self {
    Self {
      materials: materials
        .materials
        .iter()
        .filter_map(|material| Some((u16::try_from(material.id).ok()?, CollisionMaterial::from(material))))
        .collect(),
    }
  }

  /// Creates a table of `materials` by id, for tests and tools.
  pub fn new(materials: BTreeMap<u16, CollisionMaterial>) -> Self {
    Self { materials }
  }

  /// Returns material `id`, or [`CollisionMaterial::UNKNOWN`] for one missing from the library.
  pub fn get(&self, id: u16) -> CollisionMaterial {
    self.materials.get(&id).copied().unwrap_or(CollisionMaterial::UNKNOWN)
  }
}
