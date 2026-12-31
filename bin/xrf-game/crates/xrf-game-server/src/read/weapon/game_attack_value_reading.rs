use serde::Serialize;
use xrf_game_attributes::ModifierOperation;
use xrf_game_objects::EntityName;
use xrf_game_weapons::{AttackValue, WeaponAttribute, WeaponModifiers};

use crate::read::weapon::game_attack_source_reading::GameAttackSourceReading;

/// Value of an attack with everything that makes it differ from its definition. Angles are in degrees.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAttackValueReading {
  /// Attribute that items and effects modify it by, or `range` or `armor_piercing`, which have none.
  pub(crate) name: &'static str,
  /// Unit of its numbers: `deg`, `m` or `m/s`; null for a plain number.
  pub(crate) unit: Option<&'static str>,
  /// Value of the definition: that of the round for the piercing, and of the weapon for any other.
  pub(crate) base: f32,
  /// Value now.
  pub(crate) value: f32,
  /// What changes the base, in the order it applies: what items and timed effects add, then their factors, then the
  /// sources of the attack. A source that changes nothing is left out.
  pub(crate) sources: Vec<GameAttackSourceReading>,
}

impl GameAttackValueReading {
  /// Creates the reading of `value` of `attribute`, with the items and effects of `modifiers`, fired as `round`.
  pub(crate) fn of_attribute(
    attribute: WeaponAttribute,
    value: &AttackValue,
    modifiers: &WeaponModifiers<'_>,
    round: Option<&EntityName>,
  ) -> Self {
    let is_angle: bool = attribute.is_angle();
    let show = |value: f32| if is_angle { value.to_degrees() } else { value };
    let mut sources: Vec<GameAttackSourceReading> = modifiers
      .list_sourced(attribute)
      .iter()
      .filter_map(|sourced| GameAttackSourceReading::of_item(sourced, modifiers.objects))
      .chain(
        modifiers
          .get_timed(attribute)
          .into_iter()
          .flat_map(GameAttackSourceReading::of_timed),
      )
      .filter(|source| !source.is_neutral())
      .collect();

    // An attribute takes every addition before the first factor.
    sources.sort_by_key(|source| source.operation == ModifierOperation::Multiply);
    sources.extend(Self::list_sources(value, round, is_angle));

    Self {
      name: attribute.get_name(),
      unit: match attribute {
        WeaponAttribute::BulletSpeed => Some("m/s"),
        _ if is_angle => Some("deg"),
        _ => None,
      },
      base: show(value.base),
      value: show(value.current),
      sources,
    }
  }

  /// Creates the reading of `value` in `unit` named `name`, which no attribute has, fired as `round`.
  pub(crate) fn of(
    name: &'static str,
    unit: Option<&'static str>,
    value: &AttackValue,
    round: Option<&EntityName>,
  ) -> Self {
    Self {
      name,
      unit,
      base: value.base,
      value: value.current,
      sources: Self::list_sources(value, round, false).collect(),
    }
  }

  /// Describes the value, then its base and each source where it has any.
  pub(crate) fn describe(&self) -> String {
    let unit: String = self.unit.map_or_else(String::new, |unit| format!(" {unit}"));

    if self.sources.is_empty() {
      return format!("{} {:.3}{unit}", self.name, self.value);
    }

    let sources: Vec<String> = self.sources.iter().map(GameAttackSourceReading::describe).collect();

    format!(
      "{} {:.3}{unit}, from {:.3} by {}",
      self.name,
      self.value,
      self.base,
      sources.join(", ")
    )
  }

  /// Lists what changes `value` after its attribute.
  fn list_sources(
    value: &AttackValue,
    round: Option<&EntityName>,
    is_angle: bool,
  ) -> impl Iterator<Item = GameAttackSourceReading> {
    value
      .modifiers
      .iter()
      .map(move |modifier| GameAttackSourceReading::of(modifier, round, is_angle))
  }
}
