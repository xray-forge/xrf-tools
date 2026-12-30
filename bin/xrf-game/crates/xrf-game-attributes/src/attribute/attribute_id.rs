use std::cmp::Ordering;

use xrf_error::XrfResult;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of an attribute of creatures, like Unreal's `FGameplayAttribute`: its index in the game's `AttributeRegistry`.
///
/// The built-in attributes have the fixed indices below, and those that a game's definitions make follow. The index
/// holds only within one game, so a save uses the name of the attribute.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct AttributeId(StateKey);

impl Ord for AttributeId {
  /// Compares the digests, which are the same in every game, so a sorted list of attributes is still sorted once a game
  /// that numbers them otherwise loads it.
  fn cmp(&self, other: &Self) -> Ordering {
    let key = |id: &Self| (id.0.get_digest(), id.0.get_index());

    key(self).cmp(&key(other))
  }
}

impl PartialOrd for AttributeId {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl StateSerialize for AttributeId {
  /// Writes the registry name to a save. The digest takes a built-in attribute by its index and another by its name, so
  /// neither depends on the other attributes of the game.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let key: StateKey = reader.read_key(Self::SPACE)?;

    Ok(match u16::try_from(key.get_index()) {
      Ok(index) if index < Self::BUILT_IN_COUNT => Self::built_in(index),
      _ => Self(key),
    })
  }
}

impl AttributeId {
  /// Key space under which attributes are saved.
  pub const SPACE: &'static str = "attributes";

  /// Count of the built-in attributes, which are the first of every registry.
  pub(crate) const BUILT_IN_COUNT: u16 = 13;

  /// Satiety of a creature, from 0 to 1 (xray16: `m_fSatiety`).
  pub const SATIETY: Self = Self::built_in(0);
  /// Radiation that a creature holds, from 0 to 1 (xray16: `m_fRadiation`).
  pub const RADIATION: Self = Self::built_in(1);
  /// Drunkenness of a creature, from 0 to 1 (xray16: `m_fAlcohol`).
  pub const ALCOHOL: Self = Self::built_in(2);
  /// Health, which the health system keeps in the creature's record.
  pub const HEALTH: Self = Self::built_in(3);
  /// Stamina (xray16: power), which vitals keeps in the creature's stamina row.
  pub const POWER: Self = Self::built_in(4);
  /// Open wounds, which the health system keeps. An instant change closes each damage type of each wound by its size.
  /// X-Ray's `CWound::Incarnation` likewise takes `wounds_heal_perc` as a size and not a share.
  pub const WOUNDS: Self = Self::built_in(5);
  /// Health regained in a game second (xray16: `m_fV_HealthRestore`).
  pub const HEALTH_RESTORE: Self = Self::built_in(6);
  /// Size by which each damage type of a wound closes in a game second (xray16: `m_fV_WoundIncarnation`).
  pub const WOUNDS_HEALING: Self = Self::built_in(7);
  /// Stamina restored in a game second at full satiety (xray16: `m_fV_SatietyPower`).
  pub const POWER_RESTORE: Self = Self::built_in(8);
  /// Radiation lost in a game second (xray16: `m_fV_Radiation`).
  pub const RADIATION_DECAY: Self = Self::built_in(9);
  /// Weight a creature may carry, in kilograms (xray16: `MaxCarryWeight`). Its walk limit gains
  /// the sum of what modifiers add, as from `BoostMaxWeight`, and a factor alone leaves it.
  pub const CARRY_WEIGHT: Self = Self::built_in(10);
  /// Radiation gained in a game second, from what a creature wears (xray16: `m_fRadiationRestoreSpeed`). A negative
  /// amount cleanses.
  pub const RADIATION_GAIN: Self = Self::built_in(11);
  /// Satiety regained in a game second (xray16: `m_fSatietyRestoreSpeed`).
  pub const SATIETY_RESTORE: Self = Self::built_in(12);

  /// Creates the id of the built-in attribute at `index`.
  pub(crate) const fn built_in(index: u16) -> Self {
    Self(StateKey::fixed(index as u32))
  }

  /// Creates the id of the attribute `name`, at `index` of its registry, that a game's definitions make.
  pub(crate) fn declared(index: u16, name: &str) -> Self {
    Self(StateKey::named(u32::from(index), name))
  }

  /// Returns the index in its registry.
  pub fn get_index(self) -> usize {
    // An index comes from a `u16`, so it fits.
    self.0.get_index() as usize
  }
}
