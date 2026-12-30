use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_world::{Online, Store};

use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::system::effect_event::EffectEvent;
use crate::system::effect_time::EffectTime;

/// Data that effects read and write.
pub struct EffectsContext<'a> {
  pub definitions: &'a EffectDefinitions,
  pub registry: &'a AttributeRegistry,
  pub active: &'a mut Store<ActiveEffects, Online>,
  pub attributes: &'a mut Store<CreatureAttributes, Online>,
  pub events: &'a mut Vec<EffectEvent>,
  pub time: EffectTime,
}
