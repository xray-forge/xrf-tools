use xrf_collections::HashMap;

use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_id::EffectId;

/// Every effect a game knows, read once at its start and kept with its static data, never saved or digested: each
/// definition by id and key, and the effects using an item of a section applies, in the order they apply.
#[derive(Clone, Debug, Default)]
pub struct EffectDefinitions {
  definitions: Vec<EffectDefinition>,
  by_key: HashMap<String, EffectId>,
  by_item: HashMap<String, Vec<EffectId>>,
}

impl EffectDefinitions {
  /// Adds `definition` and returns its id; `None` where its key is taken or no index is left.
  pub fn add(&mut self, definition: EffectDefinition) -> Option<EffectId> {
    let id: EffectId = EffectId::new(u32::try_from(self.definitions.len()).ok()?);

    if self.by_key.contains_key(&definition.key) {
      return None;
    }

    self.by_key.insert(definition.key.clone(), id);
    self.definitions.push(definition);

    Some(id)
  }

  /// Adds `definitions` as what using an item of `section` applies, in order, and returns how many were added.
  pub fn add_item(&mut self, section: &str, definitions: Vec<EffectDefinition>) -> usize {
    let ids: Vec<EffectId> = definitions
      .into_iter()
      .filter_map(|definition| self.add(definition))
      .collect();
    let count: usize = ids.len();

    if count > 0 {
      self.by_item.insert(String::from(section), ids);
    }

    count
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
}
