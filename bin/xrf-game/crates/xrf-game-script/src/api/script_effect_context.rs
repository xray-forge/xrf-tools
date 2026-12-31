use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_effects::{EffectDefinitions, EffectRequests};
use xrf_game_world::{Online, Store};

/// Parts of the game lent to scripts for the effects on creatures and their attributes.
pub struct ScriptEffectContext<'w> {
  pub definitions: &'w EffectDefinitions,
  /// Changes of the effects on creatures, each made by the effects' next step.
  pub requests: &'w mut Store<EffectRequests, Online>,
  pub attribute_registry: &'w AttributeRegistry,
  pub attributes: &'w mut Store<CreatureAttributes, Online>,
}
