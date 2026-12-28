use uuid::Uuid;
use xrf_collections::HashMap;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_objects::{PlacementKey, Placements};
use xrf_game_volumes::VolumePart;

/// Tree spawn read in one pass: its identity, placements and their parts, game graph and patrol paths.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub placements: Placements,
  /// Volumes of the placements that have one.
  pub volumes: HashMap<PlacementKey, VolumePart>,
  pub graph: WorldGraph,
  pub patrols: GamePatrols,
}
