use std::borrow::Cow;
use std::sync::LazyLock;

use xrf_collections::HashMap;
use xrf_game_archive::StateKeySpace;
use xrf_game_definition::DefinitionChoiceValue;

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
    AttributeDefinition::configured(
      "carry_weight",
      "Kilograms added to what a creature carries",
      AttributeRange::ANY,
    ),
    AttributeDefinition::configured(
      "immunity_burn",
      "The factor a burn hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_shock",
      "The factor a shock hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_radiation",
      "The factor a radiation hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_telepatic",
      "The factor a telepatic hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_chemical_burn",
      "The factor a chemical burn hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_explosion",
      "The factor an explosion hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_strike",
      "The factor a strike hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_fire_wound",
      "The factor a fire wound hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "immunity_wound",
      "The factor a wound hit's power is taken by",
      AttributeRange::NON_NEGATIVE,
    ),
    AttributeDefinition::configured(
      "protection_radiation",
      "What a zone's radiation harm is lessened by",
      AttributeRange::ANY,
    ),
    AttributeDefinition::configured(
      "protection_telepatic",
      "What a zone's telepatic harm is lessened by",
      AttributeRange::ANY,
    ),
    AttributeDefinition::configured(
      "protection_chemical_burn",
      "What a zone's chemical burn harm is lessened by",
      AttributeRange::ANY,
    ),
  ];

  /// Returns the built-in attributes as the words a definition file names them by.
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
