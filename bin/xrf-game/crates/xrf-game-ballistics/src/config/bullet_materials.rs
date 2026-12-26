use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_gamemtl::GameMtlFile;

use crate::config::bullet_material::BulletMaterial;

/// What each game material does to bullets, by the material id the level's faces name.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct BulletMaterials {
  materials: BTreeMap<u16, BulletMaterial>,
}

impl BulletMaterials {
  /// Reads every material of `materials`.
  pub fn of_materials(materials: &GameMtlFile) -> Self {
    Self {
      materials: materials
        .materials
        .iter()
        .filter_map(|material| Some((u16::try_from(material.id).ok()?, BulletMaterial::from(material))))
        .collect(),
    }
  }

  /// Creates the table of `materials` by id, for tests and tools.
  pub fn new(materials: BTreeMap<u16, BulletMaterial>) -> Self {
    Self { materials }
  }

  /// Returns material `id`'s, [`BulletMaterial::UNKNOWN`] for one the library lacks.
  pub fn get(&self, id: u16) -> BulletMaterial {
    self.materials.get(&id).copied().unwrap_or(BulletMaterial::UNKNOWN)
  }
}
