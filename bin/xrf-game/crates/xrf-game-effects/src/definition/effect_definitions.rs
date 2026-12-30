use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_definition::{DefinitionLoader, DefinitionTable};
use xrf_game_serialization::StateKeySpace;

use crate::definition::effect::Effect;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_id::EffectId;

/// Effects of a game by id and by name. They are read once at its start and never saved or digested.
#[derive(Clone, Debug, Default)]
pub struct EffectDefinitions {
  /// Effects, in name order.
  effects: DefinitionTable<EffectId, Effect>,
  /// Definition of each effect, by name, as tools show it.
  definitions: BTreeMap<String, EffectDefinition>,
}

impl EffectDefinitions {
  /// Creates the table from `definitions` by name, with the attributes of `registry`. A part of one that names no
  /// attribute is left out.
  pub fn new(definitions: BTreeMap<String, EffectDefinition>, registry: &AttributeRegistry) -> Self {
    Self::resolve(definitions, registry, |_, _, _| {})
  }

  /// Reads every effect of `loader`, and reports a failure for each attribute that `registry` lacks and for each part
  /// that would change nothing.
  ///
  /// Such parts are an instant change to an attribute without a value of its own, a modifier on an attribute whose
  /// modifiers no system reads, modifiers of an instant effect, and a limit that no policy uses.
  pub fn read(loader: &mut DefinitionLoader, registry: &AttributeRegistry) -> Self {
    let definitions: BTreeMap<String, EffectDefinition> = loader.read::<EffectDefinition>();
    let mut read: Self = Self::resolve(definitions, registry, |name, path, message| {
      loader.push_failure::<EffectDefinition>(name, path, message);
    });

    read.effects.read_fingerprints::<EffectDefinition>(loader);

    read
  }

  fn resolve(
    definitions: BTreeMap<String, EffectDefinition>,
    registry: &AttributeRegistry,
    mut report: impl FnMut(&str, &str, String),
  ) -> Self {
    Self {
      effects: definitions
        .iter()
        .map(|(name, definition)| {
          let effect: Effect = Effect::resolve(definition, registry, &mut |path, message| report(name, path, message));

          (name.clone(), effect)
        })
        .collect(),
      definitions,
    }
  }

  /// Returns the effect of the id `effect`, or `None` for an id of other definitions.
  pub fn get(&self, effect: EffectId) -> Option<&Effect> {
    self.effects.get(effect)
  }

  /// Returns the name of `effect`, or `None` for an id of other definitions.
  pub fn get_name(&self, effect: EffectId) -> Option<&str> {
    self.effects.get_name(effect)
  }

  /// Returns the name of every effect, in order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.effects.iter_names()
  }

  /// Returns the effect named `name`.
  pub fn find(&self, name: &str) -> Option<EffectId> {
    self.effects.find(name)
  }

  /// Returns whether `effect` and `other` replace each other on a creature: they are the same, or share a stack group.
  pub fn is_same_stack(&self, effect: EffectId, other: EffectId) -> bool {
    let group = |effect: EffectId| {
      self
        .get(effect)
        .and_then(|definition| definition.stacking.group.as_ref())
    };

    effect == other || group(effect).is_some_and(|name| group(other) == Some(name))
  }

  /// Returns the key space by which a save names effects.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.effects
  }

  pub fn len(&self) -> usize {
    self.effects.len()
  }

  pub fn is_empty(&self) -> bool {
    self.effects.is_empty()
  }
}

impl Serialize for EffectDefinitions {
  /// Writes each definition under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.definitions.serialize(serializer)
  }
}
