use xrf_collections::BTreeMap;
use xrf_spawn::SpawnPatrolsChunk;

use crate::patrol::game_patrol::GamePatrol;

/// Patrol paths of the spawn by name (`CPatrolPathStorage`), such as the spawn points of story squads
/// (`patrol(spawn_point):point(0)`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GamePatrols {
  patrols: BTreeMap<String, GamePatrol>,
}

impl GamePatrols {
  /// Reads the patrols from the spawn's patrols chunk.
  pub fn of_spawn(chunk: &SpawnPatrolsChunk) -> Self {
    Self {
      patrols: chunk
        .patrols
        .iter()
        .map(|patrol| (patrol.name.clone(), GamePatrol::of_spawn(patrol)))
        .collect(),
    }
  }

  /// Returns the number of patrols.
  pub fn len(&self) -> usize {
    self.patrols.len()
  }

  pub fn is_empty(&self) -> bool {
    self.patrols.is_empty()
  }

  /// Returns patrol `name`, if it exists.
  pub fn get(&self, name: &str) -> Option<&GamePatrol> {
    self.patrols.get(name)
  }

  /// Iterates over the patrols with their names, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &GamePatrol)> {
    self.patrols.iter().map(|(name, patrol)| (name.as_str(), patrol))
  }
}
