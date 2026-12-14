use uuid::Uuid;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_spawn::SpawnPlacedObjects;

/// New game source read from the tree spawn in one pass: its identity, placed objects, game graph and patrol paths.
pub struct GameSpawn {
  /// The spawn's own GUID from its header, which X-Ray matches a save against and a recording names its tree by.
  pub guid: Uuid,
  pub placed: SpawnPlacedObjects,
  pub graph: GameGraph,
  pub patrols: GamePatrols,
}
