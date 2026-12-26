use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_gamemtl::GameMtlFile;

use crate::collision::collision_material::CollisionMaterial;

/// What each game material does to the actor crashing on it, by the material id the level's faces name.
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

  /// Creates the table of `materials` by id, for tests and tools.
  pub fn new(materials: BTreeMap<u16, CollisionMaterial>) -> Self {
    Self { materials }
  }

  /// Returns material `id`'s, [`CollisionMaterial::UNKNOWN`] for one the library lacks.
  pub fn get(&self, id: u16) -> CollisionMaterial {
    self.materials.get(&id).copied().unwrap_or(CollisionMaterial::UNKNOWN)
  }
}
