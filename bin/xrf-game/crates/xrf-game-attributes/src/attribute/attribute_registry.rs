use std::borrow::Cow;

use xrf_collections::HashMap;
use xrf_game_objects::StateKeySpace;

use crate::attribute::attribute_definition::AttributeDefinition;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_range::AttributeRange;

/// Every attribute a game knows, Unreal's attribute sets flattened into one open list: the built-in ones at their
/// `AttributeId` constants, then any declared after them, each found by name. Read once at a game's start and kept with
/// its static data, never saved or digested.
#[derive(Clone, Debug)]
pub struct AttributeRegistry {
  definitions: Vec<AttributeDefinition>,
  by_name: HashMap<Cow<'static, str>, AttributeId>,
}

impl Default for AttributeRegistry {
  /// The built-in attributes alone.
  fn default() -> Self {
    let definitions: Vec<AttributeDefinition> = Vec::from(Self::BUILT_IN);
    let by_name: HashMap<Cow<'static, str>, AttributeId> = definitions
      .iter()
      .enumerate()
      .map(|(index, definition)| (definition.name.clone(), Self::get_id(index)))
      .collect();

    Self { definitions, by_name }
  }
}

impl AttributeRegistry {
  /// The built-in attributes, each at its `AttributeId` constant's index. Immunities never fall below 0, so a boost
  /// past an immunity leaves a hit harmless rather than healing as X-Ray's unclamped `GetHitImmunity() - boost` would.
  const BUILT_IN: [AttributeDefinition; 23] = [
    AttributeDefinition::stored("satiety", 1.0, AttributeRange::SHARE),
    AttributeDefinition::stored("radiation", 0.0, AttributeRange::SHARE),
    AttributeDefinition::stored("alcohol", 0.0, AttributeRange::SHARE),
    AttributeDefinition::owned("health"),
    AttributeDefinition::owned("power"),
    AttributeDefinition::owned("wounds"),
    AttributeDefinition::configured("health.restore", AttributeRange::ANY),
    AttributeDefinition::configured("wounds.healing", AttributeRange::ANY),
    AttributeDefinition::configured("power.restore", AttributeRange::ANY),
    AttributeDefinition::configured("radiation.decay", AttributeRange::ANY),
    AttributeDefinition::configured("carry.weight", AttributeRange::ANY),
    AttributeDefinition::configured("immunity.burn", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.shock", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.radiation", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.telepatic", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.chemical_burn", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.explosion", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.strike", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.fire_wound", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("immunity.wound", AttributeRange::NON_NEGATIVE),
    AttributeDefinition::configured("protection.radiation", AttributeRange::ANY),
    AttributeDefinition::configured("protection.telepatic", AttributeRange::ANY),
    AttributeDefinition::configured("protection.chemical_burn", AttributeRange::ANY),
  ];

  /// Declares `definition` after those known and returns its id; `None` where its name is taken or no index is left.
  pub fn declare(&mut self, definition: AttributeDefinition) -> Option<AttributeId> {
    let index: u16 = u16::try_from(self.definitions.len()).ok()?;

    if self.by_name.contains_key(&definition.name) {
      return None;
    }

    let id: AttributeId = AttributeId::new(index);

    self.by_name.insert(definition.name.clone(), id);
    self.definitions.push(definition);

    Some(id)
  }

  /// Returns the attribute named `name`.
  pub fn find(&self, name: &str) -> Option<AttributeId> {
    self.by_name.get(name).copied()
  }

  /// Returns what `attribute` is; `None` for an id of another registry.
  pub fn get(&self, attribute: AttributeId) -> Option<&AttributeDefinition> {
    self.definitions.get(attribute.get_index())
  }

  pub fn len(&self) -> usize {
    self.definitions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.definitions.is_empty()
  }

  /// Returns the id of the built-in attribute at `index`, which fits: the built-in table is far shorter than `u16`.
  fn get_id(index: usize) -> AttributeId {
    AttributeId::new(u16::try_from(index).unwrap_or(u16::MAX))
  }
}

impl StateKeySpace for AttributeRegistry {
  fn get_space(&self) -> &'static str {
    AttributeId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    let index: usize = usize::try_from(index).ok()?;

    self.definitions.get(index).map(|definition| definition.name.as_ref())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self
      .find(key)
      .and_then(|attribute| u32::try_from(attribute.get_index()).ok())
  }

  fn get_count(&self) -> u32 {
    // Ids are `u16`, so the registry holds no more entries than that.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
