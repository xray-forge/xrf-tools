use serde::{Serialize, Serializer};
use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::{Archived, StateKey, StateReader, StateWriter};
use xrf_game_definition::{DefinitionValue, DefinitionValueType};

use crate::attribute::attribute_registry::AttributeRegistry;

/// A named condition value of creatures, Unreal's `FGameplayAttribute`: an index into the game's `AttributeRegistry`,
/// the built-in ones fixed below in the registry's order and any a tree declares after them. The index holds only
/// within one game: a save names the attribute by its registry name.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeId(u16);

impl Archived for AttributeId {
  /// Writes its registry name to a save, and its index at its own width to the digest, as digests have always taken
  /// it.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    match writer.is_digest() {
      true => writer.write_u16(self.0),
      false => writer.write_key(Self::SPACE, StateKey::fixed(u32::from(self.0))),
    }
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let index: u32 = reader.read_key(Self::SPACE)?.get_index();

    u16::try_from(index)
      .map(Self)
      .map_err(|_| XrfError::serialization(format!("Attribute {index} is past the attributes' ids")))
  }
}

impl Serialize for AttributeId {
  /// Writes a built-in attribute by its name, as definition files do, and one scripts declared by its number.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    match AttributeRegistry::list_choices().get(self.get_index()) {
      Some(choice) => serializer.serialize_str(choice.name),
      None => serializer.serialize_u16(self.0),
    }
  }
}

impl DefinitionValue for AttributeId {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Choice(AttributeRegistry::list_choices())
  }

  /// Reads the name of a built-in attribute.
  fn parse(text: &str) -> Result<Self, String> {
    AttributeRegistry::list_choices()
      .iter()
      .position(|choice| choice.name == text)
      .and_then(|index| u16::try_from(index).ok())
      .map(Self)
      .ok_or_else(|| <Self as DefinitionValue>::describe().describe_mismatch(text))
  }
}

impl AttributeId {
  /// The key space attributes are saved by.
  pub const SPACE: &'static str = "attributes";

  /// How fed a creature is, 0 to 1 (xray16: `m_fSatiety`).
  pub const SATIETY: Self = Self(0);
  /// The radiation a creature holds, 0 to 1 (xray16: `m_fRadiation`).
  pub const RADIATION: Self = Self(1);
  /// How drunk a creature is, 0 to 1 (xray16: `m_fAlcohol`).
  pub const ALCOHOL: Self = Self(2);
  /// Health, kept by health in the creature's record.
  pub const HEALTH: Self = Self(3);
  /// Stamina (xray16: power), kept by vitals in the creature's stamina row.
  pub const POWER: Self = Self(4);
  /// The creature's open wounds, kept by health; an instant change closes each kind of each by its size
  /// (`wounds_heal_perc`, which `CWound::Incarnation` takes as a size, not a share).
  pub const WOUNDS: Self = Self(5);
  /// Health regained a game second (xray16: `m_fV_HealthRestore`).
  pub const HEALTH_RESTORE: Self = Self(6);
  /// Size each kind of wound closes by a game second (xray16: `m_fV_WoundIncarnation`).
  pub const WOUNDS_HEALING: Self = Self(7);
  /// Stamina restored a game second at full satiety (xray16: `m_fV_SatietyPower`).
  pub const POWER_RESTORE: Self = Self(8);
  /// Radiation lost a game second (xray16: `m_fV_Radiation`).
  pub const RADIATION_DECAY: Self = Self(9);
  /// Kilograms added to both carry limits (xray16: `BoostMaxWeight`).
  pub const CARRY_WEIGHT: Self = Self(10);
  /// The factor each hit kind's power is taken by (xray16: `CHitImmunity`, less `m_fBoost*Immunity`).
  pub const IMMUNITY_BURN: Self = Self(11);
  pub const IMMUNITY_SHOCK: Self = Self(12);
  pub const IMMUNITY_RADIATION: Self = Self(13);
  pub const IMMUNITY_TELEPATIC: Self = Self(14);
  pub const IMMUNITY_CHEMICAL_BURN: Self = Self(15);
  pub const IMMUNITY_EXPLOSION: Self = Self(16);
  pub const IMMUNITY_STRIKE: Self = Self(17);
  pub const IMMUNITY_FIRE_WOUND: Self = Self(18);
  pub const IMMUNITY_WOUND: Self = Self(19);
  /// What zones' harm of a kind is lessened by (xray16: `m_fBoost*Protection`); no zone reads them yet.
  pub const PROTECTION_RADIATION: Self = Self(20);
  pub const PROTECTION_TELEPATIC: Self = Self(21);
  pub const PROTECTION_CHEMICAL_BURN: Self = Self(22);

  /// The attribute at `index` in its registry.
  pub(crate) const fn new(index: u16) -> Self {
    Self(index)
  }

  /// Returns its index in its registry.
  pub fn get_index(self) -> usize {
    usize::from(self.0)
  }
}
