use crate::data::alife::placed::spawn_placed_object::SpawnPlacedObject;
use crate::data::alife::placed::spawn_skipped_object::SpawnSkippedObject;
use crate::data::graph::graph_level::GraphLevel;

/// All objects a spawn places, with their levels and the objects that failed to read. A new game is built from it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnPlacedObjects {
  /// Game graph levels the object level ids refer to.
  pub levels: Vec<GraphLevel>,
  /// Objects read, in spawn order.
  pub objects: Vec<SpawnPlacedObject>,
  /// Objects the spawn declares.
  pub total: u32,
  /// Objects that could not be read.
  pub skipped: Vec<SpawnSkippedObject>,
}
