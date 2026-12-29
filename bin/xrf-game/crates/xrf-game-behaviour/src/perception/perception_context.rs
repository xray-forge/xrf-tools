use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::{Hit, SoundCue};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_sound::SoundRangeCache;
use xrf_game_world::{Online, Store};

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;

/// Input and output of a perception step.
///
/// The player remembers nothing. `hits` have the power left by their guards, `cues` are in the order they were made,
/// and `dead` lists the creatures reported dead since the last step.
pub struct PerceptionContext<'a> {
  pub definitions: &'a BTreeMap<EntityName, Arc<CreaturePerceptionDefinition>>,
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub hits: &'a [Hit],
  pub cues: &'a [&'a SoundCue],
  pub sound_ranges: &'a mut SoundRangeCache,
  pub dead: &'a [ObjectId],
  pub memories: &'a mut Store<CreatureMemory, Online>,
}
