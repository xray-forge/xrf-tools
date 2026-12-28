use uuid::Uuid;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_spawn::SpawnPlacedObjects;

/// Tree spawn read in one pass: its identity, placed objects, game graph and patrol paths.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub placed: SpawnPlacedObjects,
  pub graph: WorldGraph,
  pub patrols: GamePatrols,
}
