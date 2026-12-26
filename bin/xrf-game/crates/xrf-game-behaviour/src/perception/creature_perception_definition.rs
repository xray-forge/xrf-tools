use serde::Serialize;
use xrf_game_definition::Definition;

use crate::perception::creature_perception_kind::CreaturePerceptionKind;
use crate::perception::hearing::creature_hearing::CreatureHearing;
use crate::perception::memory_capacity::MemoryCapacity;

/// What creatures of a sort notice, and how much of it they remember.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreaturePerceptionKind)]
pub struct CreaturePerceptionDefinition {
  /// How much it remembers.
  pub memory: MemoryCapacity,
  /// What it makes of the sounds reaching it.
  pub hearing: CreatureHearing,
}
