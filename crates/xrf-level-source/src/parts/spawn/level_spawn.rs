use std::collections::HashMap;

use xrf_spawn::{AlifeObject, SpawnLevelArrival};

use crate::spawn::LevelSpawnRelease;

/// Objects the game spawns on a level, taken from the game-wide spawn.
pub struct LevelSpawn {
  /// Every object on the level, including those a new game releases.
  pub objects: Vec<AlifeObject>,
  /// Actor positions of level changers leading here, where the level opens.
  pub arrivals: Vec<SpawnLevelArrival>,
  /// Objects a new game releases, by index in `objects`, with the reason.
  pub releases: HashMap<usize, LevelSpawnRelease>,
}

impl LevelSpawn {
  /// Returns why a new game releases the object at `index`, if it does.
  pub fn get_release(&self, index: usize) -> Option<LevelSpawnRelease> {
    self.releases.get(&index).copied()
  }

  /// Lists the objects a new game keeps.
  pub fn list_kept(&self) -> impl Iterator<Item = &AlifeObject> {
    self
      .objects
      .iter()
      .enumerate()
      .filter(|(index, _)| !self.releases.contains_key(index))
      .map(|(_, object)| object)
  }
}
