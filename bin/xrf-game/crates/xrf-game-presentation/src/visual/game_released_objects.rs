use xrf_collections::HashMap;
use xrf_game_objects::EntityName;
use xrf_game_server::GameConfigs;
use xrf_level_source::LevelSpawnRelease;

/// Placed objects that a new game takes away again before the player first enters their level, by name.
///
/// The configs list them as X-Ray's spawn names objects, so each name is spelt here as a placement's.
pub(crate) struct GameReleasedObjects {
  released: HashMap<String, LevelSpawnRelease>,
}

impl GameReleasedObjects {
  /// Reads the lists of `configs`.
  pub(crate) fn read(configs: &GameConfigs) -> Self {
    Self {
      released: LevelSpawnRelease::read_new_game(configs.get_project())
        .into_iter()
        .map(|(name, release)| (String::from(EntityName::new(&name).as_str()), release))
        .collect(),
    }
  }

  /// Returns whether a new game releases the object `name`, which may be a box of items.
  pub(crate) fn contains(&self, name: &str, is_box: bool) -> bool {
    LevelSpawnRelease::find(&self.released, name, is_box).is_some()
  }
}
