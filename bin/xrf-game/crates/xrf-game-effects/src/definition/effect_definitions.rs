use xrf_collections::HashMap;
use xrf_game_archive::StateKeySpace;
use xrf_game_attributes::{AttributeBase, AttributeId, AttributeRegistry};

use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_id::EffectId;
use crate::definition::effect_refusal::EffectRefusal;

/// Every effect a game knows, read once at its start and kept with its static data, never saved or digested: each
/// definition by id and key, and the effects using an item of a section applies, in the order they apply.
#[derive(Clone, Debug, Default)]
pub struct EffectDefinitions {
  definitions: Vec<EffectDefinition>,
  by_key: HashMap<String, EffectId>,
  by_item: HashMap<String, Vec<EffectId>>,
}

impl EffectDefinitions {
  /// Adds `definition` and returns its id, once `registry` shows each of its parts changes something: an instant change
  /// goes to an attribute with a value (stored or owned), a modifier to one whose modifiers are read (stored or
  /// configured).
  ///
  /// # Errors
  ///
  /// Refuses a key taken, no id left, and a part acting on an attribute where it changes nothing.
  pub fn add(&mut self, definition: EffectDefinition, registry: &AttributeRegistry) -> Result<EffectId, EffectRefusal> {
    Self::check(&definition, registry)?;

    if self.by_key.contains_key(&definition.key) {
      return Err(EffectRefusal::KeyTaken { key: definition.key });
    }

    let Ok(index) = u32::try_from(self.definitions.len()) else {
      return Err(EffectRefusal::Full { key: definition.key });
    };
    let id: EffectId = EffectId::new(index, &definition.key);

    self.by_key.insert(definition.key.clone(), id);
    self.definitions.push(definition);

    Ok(id)
  }

  /// Adds `definitions` as what using an item of `section` applies, in order, by `registry` as `add` checks each, and
  /// returns those refused; the item applies the rest.
  pub fn add_item(
    &mut self,
    section: &str,
    definitions: Vec<EffectDefinition>,
    registry: &AttributeRegistry,
  ) -> Vec<EffectRefusal> {
    let mut ids: Vec<EffectId> = Vec::with_capacity(definitions.len());
    let mut refused: Vec<EffectRefusal> = Vec::new();

    for definition in definitions {
      match self.add(definition, registry) {
        Ok(id) => ids.push(id),
        Err(refusal) => refused.push(refusal),
      }
    }

    if !ids.is_empty() {
      self.by_item.insert(String::from(section), ids);
    }

    refused
  }

  /// Returns what `effect` is; `None` for an id of other definitions.
  pub fn get(&self, effect: EffectId) -> Option<&EffectDefinition> {
    self.definitions.get(effect.get_index())
  }

  /// Returns the effect keyed `key`.
  pub fn find(&self, key: &str) -> Option<EffectId> {
    self.by_key.get(key).copied()
  }

  /// Returns the effects using an item of `section` applies, in order; empty for an item that applies none.
  pub fn get_item(&self, section: &str) -> &[EffectId] {
    self.by_item.get(section).map_or(&[], Vec::as_slice)
  }

  pub fn len(&self) -> usize {
    self.definitions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.definitions.is_empty()
  }

  /// Checks that each of `definition`'s instant changes and modifiers acts on an attribute of `registry` where it
  /// changes something.
  fn check(definition: &EffectDefinition, registry: &AttributeRegistry) -> Result<(), EffectRefusal> {
    let base = |attribute: AttributeId| registry.get(attribute).map(|known| known.base);
    let name = |attribute: AttributeId| {
      registry
        .get(attribute)
        .map_or_else(|| format!("{attribute:?}"), |known| known.name.to_string())
    };

    for change in &definition.changes {
      if !matches!(
        base(change.attribute),
        Some(AttributeBase::Stored { .. } | AttributeBase::Owned)
      ) {
        return Err(EffectRefusal::NotChangeable {
          key: definition.key.clone(),
          attribute: name(change.attribute),
        });
      }
    }

    for modifier in &definition.modifiers {
      if !matches!(
        base(modifier.attribute),
        Some(AttributeBase::Stored { .. } | AttributeBase::Configured)
      ) {
        return Err(EffectRefusal::NotModifiable {
          key: definition.key.clone(),
          attribute: name(modifier.attribute),
        });
      }
    }

    Ok(())
  }
}

impl StateKeySpace for EffectDefinitions {
  fn get_space(&self) -> &'static str {
    EffectId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self
      .definitions
      .get(usize::try_from(index).ok()?)
      .map(|definition| definition.key.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self.find(key).map(|effect| effect.get_number())
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table holds no more entries than that.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
