use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_definition::DefinitionLoader;
use xrf_game_serialization::StateKeySpace;

use crate::definition::effect::Effect;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_id::EffectId;

/// Effects of a game by id and by name. They are read once at its start and never saved or digested.
#[derive(Clone, Debug, Default)]
pub struct EffectDefinitions {
  /// Sorted names. The index of a name is its id.
  names: Vec<String>,
  /// Definition of each name, by the same index.
  definitions: Vec<EffectDefinition>,
  /// Effect of each definition, by the same index.
  effects: Vec<Effect>,
  /// Fingerprint of each definition read from a tree, by the same index (`DefinitionLoader::find_fingerprint`).
  fingerprints: Vec<Option<u64>>,
}

impl EffectDefinitions {
  /// Creates the table from `definitions` by name, with the attributes of `registry`. A part of one that names no
  /// attribute is left out.
  pub fn new(definitions: BTreeMap<String, EffectDefinition>, registry: &AttributeRegistry) -> Self {
    let effects: Vec<Effect> = definitions
      .values()
      .map(|definition| Effect::resolve(definition, registry, &mut |_, _| {}))
      .collect();

    Self::of_effects(definitions, effects)
  }

  /// Reads every effect of `loader`, and reports a failure for each attribute that `registry` lacks and for each part
  /// that would change nothing.
  ///
  /// Such parts are an instant change to an attribute without a value of its own, a modifier on an attribute whose
  /// modifiers no system reads, modifiers of an instant effect, and a limit that no policy uses.
  pub fn read(loader: &mut DefinitionLoader, registry: &AttributeRegistry) -> Self {
    let definitions: BTreeMap<String, EffectDefinition> = loader.read::<EffectDefinition>();

    let effects: Vec<Effect> = definitions
      .iter()
      .map(|(name, definition)| {
        Effect::resolve(definition, registry, &mut |path, message| {
          loader.push_failure::<EffectDefinition>(name, path, message);
        })
      })
      .collect();

    Self {
      fingerprints: definitions
        .keys()
        .map(|name| loader.find_fingerprint::<EffectDefinition>(name))
        .collect(),
      ..Self::of_effects(definitions, effects)
    }
  }

  fn of_effects(definitions: BTreeMap<String, EffectDefinition>, effects: Vec<Effect>) -> Self {
    let (names, definitions): (Vec<String>, Vec<EffectDefinition>) = definitions.into_iter().unzip();

    Self {
      names,
      definitions,
      effects,
      fingerprints: Vec::new(),
    }
  }

  /// Returns the effect of the id `effect`, or `None` for an id of other definitions.
  pub fn get(&self, effect: EffectId) -> Option<&Effect> {
    self.effects.get(effect.get_index())
  }

  /// Returns the name of `effect`, or `None` for an id of other definitions.
  pub fn get_name(&self, effect: EffectId) -> Option<&str> {
    self.names.get(effect.get_index()).map(String::as_str)
  }

  /// Returns the name of every effect, in order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.names.iter().map(String::as_str)
  }

  /// Returns the effect named `name`.
  pub fn find(&self, name: &str) -> Option<EffectId> {
    let index: usize = self.names.binary_search_by(|known| known.as_str().cmp(name)).ok()?;

    Some(EffectId::new(u32::try_from(index).ok()?, name))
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

  pub fn len(&self) -> usize {
    self.definitions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.definitions.is_empty()
  }
}

impl Serialize for EffectDefinitions {
  /// Writes each definition under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.names.iter().zip(&self.definitions))
  }
}

impl StateKeySpace for EffectDefinitions {
  fn get_space(&self) -> &'static str {
    EffectId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self.names.get(usize::try_from(index).ok()?).map(String::as_str)
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self.find(key).map(|effect| effect.get_number())
  }

  fn find_fingerprint(&self, index: u32) -> Option<u64> {
    self.fingerprints.get(usize::try_from(index).ok()?).copied()?
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table never holds more entries.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
