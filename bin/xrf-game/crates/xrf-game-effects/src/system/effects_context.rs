use xrf_game_attributes::{AttributeRegistry, CreatureAttributeChange, CreatureAttributes};
use xrf_game_world::{Online, Store};

use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::system::effect_event::EffectEvent;

/// What effects read and write: the effects and attributes the game knows, the world's active effects and attribute
/// rows, where events go, where instant changes to attributes other systems keep go for those systems to take, and the
/// tick rows change on.
pub struct EffectsContext<'a> {
  pub definitions: &'a EffectDefinitions,
  pub registry: &'a AttributeRegistry,
  pub active: &'a mut Store<ActiveEffects, Online>,
  pub attributes: &'a mut Store<CreatureAttributes, Online>,
  pub events: &'a mut Vec<EffectEvent>,
  pub changes: &'a mut Vec<CreatureAttributeChange>,
  pub tick: u64,
}
