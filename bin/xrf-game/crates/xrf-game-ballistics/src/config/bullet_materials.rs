use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xrf_collections::BTreeMap;

use crate::config::bullet_material::BulletMaterial;

/// Effect of each game material on bullets, by the material id of the level's faces.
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

  /// Creates a table of `materials` by id, for tests and tools.
  pub fn new(materials: BTreeMap<u16, BulletMaterial>) -> Self {
    Self { materials }
  }

  /// Returns material `id`, or [`BulletMaterial::UNKNOWN`] for one missing from the library.
  pub fn get(&self, id: u16) -> BulletMaterial {
    self.materials.get(&id).copied().unwrap_or(BulletMaterial::UNKNOWN)
  }
}
