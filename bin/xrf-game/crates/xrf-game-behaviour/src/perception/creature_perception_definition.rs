use serde::Serialize;
use xrf_game_definition::Definition;

use crate::perception::creature_perception_kind::CreaturePerceptionKind;
use crate::perception::hearing::creature_hearing::CreatureHearing;
use crate::perception::memory_capacity::MemoryCapacity;

/// Senses and memory of creatures of a sort.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreaturePerceptionKind)]
pub struct CreaturePerceptionDefinition {
  /// Limits of the creature's memory.
  pub memory: MemoryCapacity,
  /// Hearing of the creature.
  pub hearing: CreatureHearing,
}
