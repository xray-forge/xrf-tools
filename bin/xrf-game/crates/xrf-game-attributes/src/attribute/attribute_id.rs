use serde::{Serialize, Serializer};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

use crate::attribute::attribute_registry::AttributeRegistry;

/// Id of an attribute of creatures, like Unreal's `FGameplayAttribute`: its index in the game's `AttributeRegistry`.
///
/// The built-in attributes have the fixed indices below, and those a tree declares follow. The index holds only within
/// one game, so a save uses the name of the attribute.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeId(u16);

impl StateSerialize for AttributeId {
  /// Writes the registry name to a save, and the index to the digest.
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
  /// Writes a built-in attribute by its name, as definition files do, and one declared by scripts by its number.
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
  /// Key space under which attributes are saved.
  pub const SPACE: &'static str = "attributes";

  /// Satiety of a creature, from 0 to 1 (xray16: `m_fSatiety`).
  pub const SATIETY: Self = Self(0);
  /// Radiation that a creature holds, from 0 to 1 (xray16: `m_fRadiation`).
  pub const RADIATION: Self = Self(1);
  /// Drunkenness of a creature, from 0 to 1 (xray16: `m_fAlcohol`).
  pub const ALCOHOL: Self = Self(2);
  /// Health, which the health system keeps in the creature's record.
  pub const HEALTH: Self = Self(3);
  /// Stamina (xray16: power), which vitals keeps in the creature's stamina row.
  pub const POWER: Self = Self(4);
  /// Open wounds, which the health system keeps. An instant change closes each damage type of each wound by its size.
  /// X-Ray's `CWound::Incarnation` likewise takes `wounds_heal_perc` as a size and not a share.
  pub const WOUNDS: Self = Self(5);
  /// Health regained in a game second (xray16: `m_fV_HealthRestore`).
  pub const HEALTH_RESTORE: Self = Self(6);
  /// Size by which each damage type of a wound closes in a game second (xray16: `m_fV_WoundIncarnation`).
  pub const WOUNDS_HEALING: Self = Self(7);
  /// Stamina restored in a game second at full satiety (xray16: `m_fV_SatietyPower`).
  pub const POWER_RESTORE: Self = Self(8);
  /// Radiation lost in a game second (xray16: `m_fV_Radiation`).
  pub const RADIATION_DECAY: Self = Self(9);
  /// Weight added to both carry limits, in kilograms (xray16: `BoostMaxWeight`).
  pub const CARRY_WEIGHT: Self = Self(10);
  /// Factors on the power of each damage type, `immunity_` before its name (xray16: `CHitImmunity`, less
  /// `m_fBoost*Immunity`).
  pub const IMMUNITY_BURN: Self = Self(11);
  pub const IMMUNITY_SHOCK: Self = Self(12);
  pub const IMMUNITY_RADIATION: Self = Self(13);
  pub const IMMUNITY_PSYCHIC: Self = Self(14);
  pub const IMMUNITY_CHEMICAL: Self = Self(15);
  pub const IMMUNITY_EXPLOSION: Self = Self(16);
  pub const IMMUNITY_IMPACT: Self = Self(17);
  pub const IMMUNITY_BULLET: Self = Self(18);
  pub const IMMUNITY_CUT: Self = Self(19);
  /// Amounts taken off the power of a damage type, `protection_` before its name (xray16: `m_fBoost*Protection`). The
  /// health system takes the first off radiation hits, and nothing reads the other two yet.
  pub const PROTECTION_RADIATION: Self = Self(20);
  pub const PROTECTION_PSYCHIC: Self = Self(21);
  pub const PROTECTION_CHEMICAL: Self = Self(22);

  /// Creates the id of the attribute at `index` of its registry.
  pub(crate) const fn new(index: u16) -> Self {
    Self(index)
  }

  /// Returns the index in its registry.
  pub fn get_index(self) -> usize {
    usize::from(self.0)
  }
}
