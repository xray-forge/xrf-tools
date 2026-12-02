use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_spawn::SpawnPlacedObjects;

/// New game source read from the tree spawn in one pass: placed objects, game graph and patrol paths.
pub struct GameSpawn {
  pub placed: SpawnPlacedObjects,
  pub graph: GameGraph,
  pub patrols: GamePatrols,
}
