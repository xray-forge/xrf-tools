use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::patrol::game_patrol::GamePatrol;
use crate::patrol::game_patrol_builder::GamePatrolBuilder;

/// Patrol paths of a level by name (`CPatrolPathStorage`), such as the spawn points of story squads
/// (`patrol(spawn_point):point(0)`). Another level may use the same names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GamePatrols {
  patrols: BTreeMap<String, GamePatrol>,
}

impl GamePatrols {
  /// Checks `patrol` and adds it as `name`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the patrol when another has its name, or when a point or link of it is refused.
  pub fn add(&mut self, name: String, patrol: GamePatrolBuilder) -> XrfResult {
    if self.patrols.contains_key(&name) {
      return Err(XrfError::invalid(format!("Two patrols are called '{name}'")));
    }

    let patrol: GamePatrol = patrol.build(&name)?;

    self.patrols.insert(name, patrol);

    Ok(())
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
