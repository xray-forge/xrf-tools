use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_gamemtl::{GameMtlFile, GameMtlPair};

use crate::material::material_sound_set::MaterialSoundSet;

/// Sounds one owner material makes against every other material, by the other's id: the actor's (`creatures\actor`)
/// against the ground it walks, as `CMaterialManager` reads its pair. Read once a game from `gamemtl.xr`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct MaterialSoundTable {
  sets: BTreeMap<u16, MaterialSoundSet>,
}

impl MaterialSoundTable {
  /// X-Ray actor material, paired with the ground for its sounds.
  pub const ACTOR_MATERIAL: &'static str = "creatures\\actor";

  /// Reads the pairs of material `owner` in `materials`; empty, with a warning, when the library has no such material.
  pub fn of_materials(materials: &GameMtlFile, owner: &str) -> Self {
    let Some(owner) = materials.find_material_by_name(owner) else {
      log::warn!("The game materials hold no '{owner}'; its steps and impacts play no sound");

      return Self::default();
    };
    let mut sets: BTreeMap<u16, MaterialSoundSet> = BTreeMap::new();

    for material in &materials.materials {
      let (Some(pair), Ok(id)) = (materials.find_pair(owner.id, material.id), u16::try_from(material.id)) else {
        continue;
      };
      let set: MaterialSoundSet = MaterialSoundSet {
        steps: Self::split(&pair.step_sounds),
        collides: Self::split(&pair.collide_sounds),
      };

      if !set.steps.is_empty() || !set.collides.is_empty() {
        sets.insert(id, set);
      }
    }

    Self { sets }
  }

  /// Creates a table of `sets` by material id, for tests and tools.
  pub fn new(sets: BTreeMap<u16, MaterialSoundSet>) -> Self {
    Self { sets }
  }

  /// Returns the sounds against `material`; `None` where its pair has none.
  pub fn get(&self, material: u16) -> Option<&MaterialSoundSet> {
    self.sets.get(&material)
  }

  /// Returns every sound of the table, one named by several pairs each time.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .sets
      .values()
      .flat_map(|set| set.steps.iter().chain(&set.collides))
      .map(String::as_str)
  }

  fn split(list: &str) -> Vec<String> {
    GameMtlPair::split_list(list).into_iter().map(String::from).collect()
  }
}
