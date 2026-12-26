use xrf_game_contract::{Hit, SoundCue};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_sound::SoundRangeCache;
use xrf_game_world::{Online, Store};

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::perception_definitions::PerceptionDefinitions;

/// Per-step perception context: what creatures notice and remember, the object registry, read for who lives and
/// where they stand, the player, who remembers nothing, the tick's hits as their guards left them, its sounds in the
/// order they were made and how far each carries, the creatures told dead since the last step, and the creatures'
/// memories, which the step writes.
pub struct PerceptionContext<'a> {
  pub definitions: &'a PerceptionDefinitions,
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub hits: &'a [Hit],
  pub cues: &'a [&'a SoundCue],
  pub sound_ranges: &'a mut SoundRangeCache,
  pub dead: &'a [ObjectId],
  pub memories: &'a mut Store<CreatureMemory, Online>,
}
