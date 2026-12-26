use crate::data::alife::alife_object::AlifeObject;
use crate::data::alife::placed::spawn_level_arrival::SpawnLevelArrival;
use crate::data::alife::placed::spawn_skipped_object::SpawnSkippedObject;

/// Objects and player arrivals of one level, with the objects of the spawn that could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnLevelObjects {
  /// Objects on the level, in spawn order.
  pub objects: Vec<AlifeObject>,
  /// Arrivals from level changers that lead to this level, in spawn order.
  pub arrivals: Vec<SpawnLevelArrival>,
  /// Objects the whole spawn declares, on every level.
  pub total: u32,
  /// Objects of the whole spawn that could not be read; their level is unknown.
  pub skipped: Vec<SpawnSkippedObject>,
}
