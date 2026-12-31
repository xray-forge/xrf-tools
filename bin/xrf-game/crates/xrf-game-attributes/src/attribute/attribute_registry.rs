use std::borrow::Cow;
use std::sync::LazyLock;

use xrf_collections::HashMap;
use xrf_game_definition::DefinitionChoiceValue;
use xrf_game_serialization::StateKeySpace;
use xrf_text::EditDistance;

use crate::attribute::attribute_base::AttributeBase;
use crate::attribute::attribute_definition::AttributeDefinition;
use crate::attribute::attribute_error::AttributeError;
use crate::attribute::attribute_id::AttributeId;
use crate::attribute::attribute_name::AttributeName;
use crate::attribute::attribute_range::AttributeRange;
use crate::modifier::attribute_modifier::AttributeModifier;
use crate::modifier::attribute_modifier_definition::AttributeModifierDefinition;

/// Attributes of a game, found by id and by name: the built-in ones at their `AttributeId` constants, then those that
/// its definitions make. It is read once at a game's start and never saved or digested.
#[derive(Clone, Debug)]
pub struct AttributeRegistry {
  definitions: Vec<AttributeDefinition>,
  by_name: HashMap<Cow<'static, str>, AttributeId>,
}

impl Default for AttributeRegistry {
  /// Creates a registry of the built-in attributes.
  fn default() -> Self {
    let definitions: Vec<AttributeDefinition> = Vec::from(Self::BUILT_IN);
    let by_name: HashMap<Cow<'static, str>, AttributeId> = definitions
      .iter()
      .zip(0..)
      .map(|(definition, index)| (definition.name.clone(), AttributeId::built_in(index)))
      .collect();

    Self { definitions, by_name }
  }
}

impl AttributeRegistry {
  /// Built-in attributes, each at the index of its `AttributeId` constant.
  const BUILT_IN: [AttributeDefinition; AttributeId::BUILT_IN_COUNT as usize] = [
    AttributeDefinition::stored("satiety", "How fed a creature is, 0 to 1", 1.0, AttributeRange::SHARE),
    AttributeDefinition::stored(
      "radiation",
      "The radiation a creature holds, 0 to 1",
      0.0,
      AttributeRange::SHARE,
    ),
    AttributeDefinition::stored("alcohol", "How drunk a creature is, 0 to 1", 0.0, AttributeRange::SHARE),
    AttributeDefinition::owned("health", "Health, 0 to 1"),
    AttributeDefinition::owned("power", "Stamina, 0 to 1"),
    AttributeDefinition::owned("wounds", "Open wounds: a change closes each by its size"),
    AttributeDefinition::configured("health_restore", "Health regained a game second", AttributeRange::ANY),
    AttributeDefinition::configured(
      "wounds_healing",
      "Size each wound closes by a game second",
      AttributeRange::ANY,
    ),
    AttributeDefinition::configured(
      "power_restore",
      "Stamina restored a game second at full satiety",
      AttributeRange::ANY,
    ),
    AttributeDefinition::configured("radiation_decay", "Radiation lost a game second", AttributeRange::ANY),
    AttributeDefinition::configured("carry_weight", "Kilograms a creature may carry", AttributeRange::ANY),
    AttributeDefinition::configured("radiation_gain", "Radiation gained a game second", AttributeRange::ANY),
    AttributeDefinition::configured("satiety_restore", "Satiety regained a game second", AttributeRange::ANY),
  ];

  /// Returns the built-in attributes as the words for them in a definition file.
  pub(crate) fn list_choices() -> &'static [DefinitionChoiceValue] {
    static CHOICES: LazyLock<Vec<DefinitionChoiceValue>> = LazyLock::new(|| {
      AttributeRegistry::BUILT_IN
        .into_iter()
        .filter_map(|definition| match definition.name {
          Cow::Borrowed(name) => Some(DefinitionChoiceValue {
            name,
            help: definition.help,
          }),
          Cow::Owned(_) => None,
        })
        .collect()
    });

    &CHOICES
  }

  /// Adds `definition` after the known ones and returns its id, or `None` if its name is taken or no index is left.
  pub fn declare(&mut self, definition: AttributeDefinition) -> Option<AttributeId> {
    let index: u16 = u16::try_from(self.definitions.len()).ok()?;

    if self.by_name.contains_key(&definition.name) {
      return None;
    }

    let id: AttributeId = AttributeId::declared(index, &definition.name);

    self.by_name.insert(definition.name.clone(), id);
    self.definitions.push(definition);

    Some(id)
  }

  /// Returns the attribute named `name`.
  pub fn find(&self, name: &str) -> Option<AttributeId> {
    self.by_name.get(name).copied()
  }

  /// Returns the attribute that a definition file names `name`.
  ///
  /// # Errors
  ///
  /// Returns the reason that the game has no such attribute, naming the closest one, phrased with the field as its
  /// subject.
  pub fn resolve(&self, name: &AttributeName) -> Result<AttributeId, String> {
    let name: &str = name.as_str();

    self.find(name).ok_or_else(|| {
      let names = self.definitions.iter().map(|definition| definition.name.as_ref());

      match EditDistance::find_closest(name, names) {
        Some(closest) => format!("'{name}' is no attribute of this game; did you mean '{closest}'?"),
        None => format!("'{name}' is no attribute of this game"),
      }
    })
  }

  /// Returns the attribute named `name` if creatures store a value of it, which may then be set.
  ///
  /// # Errors
  ///
  /// Returns an error for a name of no attribute and for an attribute that is not stored.
  pub fn resolve_stored(&self, name: &AttributeName) -> Result<AttributeId, AttributeError> {
    let attribute: AttributeId = self
      .resolve(name)
      .map_err(|reason| AttributeError::Unknown { reason })?;

    if !self.get(attribute).is_some_and(AttributeDefinition::is_stored) {
      return Err(AttributeError::NotStored {
        attribute: String::from(name.as_str()),
      });
    }

    Ok(attribute)
  }

  /// Returns the modifier that `definition` writes.
  ///
  /// # Errors
  ///
  /// Returns the reason that the game has no such attribute, or that no system reads modifiers of it, phrased with the
  /// field as its subject.
  pub fn resolve_modifier(&self, definition: &AttributeModifierDefinition) -> Result<AttributeModifier, String> {
    let attribute: AttributeId = self.resolve(&definition.attribute)?;

    if self
      .get(attribute)
      .is_some_and(|known| known.base == AttributeBase::Owned)
    {
      return Err(String::from(
        "is a value no system reads modifiers of: only the changes of an effect may name it",
      ));
    }

    Ok(AttributeModifier {
      attribute,
      operation: definition.operation,
      magnitude: definition.magnitude,
    })
  }

  /// Returns the definition of `attribute`, or `None` for an id of another registry.
  pub fn get(&self, attribute: AttributeId) -> Option<&AttributeDefinition> {
    self.definitions.get(attribute.get_index())
  }

  /// Returns every attribute with its id, in the order of the ids.
  pub fn iter(&self) -> impl Iterator<Item = (AttributeId, &AttributeDefinition)> {
    self
      .definitions
      .iter()
      .filter_map(|definition| Some((self.find(&definition.name)?, definition)))
  }

  pub fn len(&self) -> usize {
    self.definitions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.definitions.is_empty()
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

  fn find_fingerprint(&self, _: u32) -> Option<u64> {
    None
  }

  fn get_count(&self) -> u32 {
    // Ids are `u16`, so the registry never holds more entries.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
