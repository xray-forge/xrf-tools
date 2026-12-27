use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeBase, AttributeId, AttributeRegistry};
use xrf_game_definition::DefinitionLoader;
use xrf_game_serialization::StateKeySpace;

use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_id::EffectId;
use crate::definition::stack_policy::StackPolicy;

/// Effects of a game by id and by name. They are read once at its start and never saved or digested.
#[derive(Clone, Debug, Default)]
pub struct EffectDefinitions {
  /// Sorted names. The index of a name is its id.
  names: Vec<String>,
  /// Definition of each name, by the same index.
  definitions: Vec<EffectDefinition>,
  /// Fingerprint of each definition read from a tree, by the same index (`DefinitionLoader::find_fingerprint`).
  fingerprints: Vec<Option<u64>>,
}

impl EffectDefinitions {
  /// Creates the table from `definitions` by name.
  pub fn new(definitions: BTreeMap<String, EffectDefinition>) -> Self {
    let (names, definitions): (Vec<String>, Vec<EffectDefinition>) = definitions.into_iter().unzip();

    Self {
      names,
      definitions,
      fingerprints: Vec::new(),
    }
  }

  /// Reads every effect of `loader`, and reports a failure for each part that would change nothing.
  ///
  /// Such parts are an instant change to an attribute without a value of its own, a modifier on an attribute whose
  /// modifiers no system reads, modifiers of an instant effect, and a limit that no policy uses.
  pub fn read(loader: &mut DefinitionLoader, registry: &AttributeRegistry) -> Self {
    let definitions: BTreeMap<String, EffectDefinition> = loader.read::<EffectDefinition>();

    for (name, definition) in &definitions {
      Self::check(definition, registry, &mut |path, message| {
        loader.push_failure::<EffectDefinition>(name, path, message);
      });
    }

    Self {
      fingerprints: definitions
        .keys()
        .map(|name| loader.find_fingerprint::<EffectDefinition>(name))
        .collect(),
      ..Self::new(definitions)
    }
  }

  /// Returns the definition of `effect`, or `None` for an id of other definitions.
  pub fn get(&self, effect: EffectId) -> Option<&EffectDefinition> {
    self.definitions.get(effect.get_index())
  }

  /// Returns the name of `effect`, or `None` for an id of other definitions.
  pub fn get_name(&self, effect: EffectId) -> Option<&str> {
    self.names.get(effect.get_index()).map(String::as_str)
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

  /// Calls `refuse` for each part of `definition` that would change nothing, with the path of its field.
  fn check(definition: &EffectDefinition, registry: &AttributeRegistry, refuse: &mut dyn FnMut(&str, String)) {
    let base = |attribute: AttributeId| registry.get(attribute).map(|known| known.base);

    for (index, change) in definition.changes.iter().enumerate() {
      if !matches!(
        base(change.attribute),
        Some(AttributeBase::Stored { .. } | AttributeBase::Owned)
      ) {
        refuse(
          &format!("changes.{}.attribute", index + 1),
          String::from("is a rate or a factor, with no value to change at once: write it under modifiers"),
        );
      }
    }

    for (index, modifier) in definition.modifiers.iter().enumerate() {
      if !matches!(
        base(modifier.attribute),
        Some(AttributeBase::Stored { .. } | AttributeBase::Configured)
      ) {
        refuse(
          &format!("modifiers.{}.attribute", index + 1),
          String::from("is a value no system reads modifiers of: write it under changes"),
        );
      }
    }

    if definition.duration == EffectDuration::Instant && !definition.modifiers.is_empty() {
      refuse(
        "modifiers",
        String::from("hold while an effect lasts, and this one is instant: give it a duration"),
      );
    }

    if definition.stacking.limit.is_some() && definition.stacking.policy != StackPolicy::Stack {
      refuse("stacking.limit", String::from("counts only under the 'stack' policy"));
    }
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
