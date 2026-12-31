use serde::Serialize;
use xrf_game_attributes::{AttributeAggregate, ModifierOperation, SourcedModifier};
use xrf_game_objects::{EntityName, ObjectRegistry};
use xrf_game_weapons::{AttackModifier, AttackSource};

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Change that one source makes to a value of an attack. Added angles are in degrees.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAttackSourceReading {
  /// Source: `item`, `timed_effects`, `round`, `weapon`, `wear`, `holder` or `damage_dealt`.
  pub(crate) source: &'static str,
  /// Item fitted in the weapon or worn by its holder; null for any other source.
  pub(crate) item: Option<GameInspectRelative>,
  /// Entity of the round; null for any other source.
  pub(crate) entity: Option<String>,
  /// Way the magnitude applies: `add` or `multiply`.
  pub(crate) operation: ModifierOperation,
  pub(crate) magnitude: f32,
}

impl GameAttackSourceReading {
  /// Creates the reading of the modifier of an item; `None` for an item that `objects` lost.
  pub(crate) fn of_item(sourced: &SourcedModifier, objects: &ObjectRegistry) -> Option<Self> {
    Some(Self {
      item: Some(GameInspectRelative::find(objects, sourced.source)?),
      ..Self::new("item", sourced.modifier.operation, sourced.modifier.magnitude)
    })
  }

  /// Creates the readings of the sum of timed effects: what they add, and their factor.
  pub(crate) const fn of_timed(timed: &AttributeAggregate) -> [Self; 2] {
    [
      Self::new("timed_effects", ModifierOperation::Add, timed.add),
      Self::new("timed_effects", ModifierOperation::Multiply, timed.multiply),
    ]
  }

  /// Returns whether it changes no value, as a factor of 1 or an amount of 0.
  pub(crate) fn is_neutral(&self) -> bool {
    match self.operation {
      ModifierOperation::Add => self.magnitude == 0.0,
      ModifierOperation::Multiply => self.magnitude == 1.0,
    }
  }

  /// Creates the reading of `modifier`, which `round` makes where the source is the round. An amount added to an angle,
  /// as `is_angle` tells, comes in radians.
  pub(crate) fn of(modifier: &AttackModifier, round: Option<&EntityName>, is_angle: bool) -> Self {
    let AttackModifier {
      source,
      operation,
      magnitude,
    } = *modifier;
    let name: &'static str = match source {
      AttackSource::Round => "round",
      AttackSource::Weapon => "weapon",
      AttackSource::Wear => "wear",
      AttackSource::Holder => "holder",
      AttackSource::DamageDealt => "damage_dealt",
    };
    let magnitude: f32 = if is_angle && operation == ModifierOperation::Add {
      magnitude.to_degrees()
    } else {
      magnitude
    };

    Self {
      entity: round
        .filter(|_| source == AttackSource::Round)
        .map(EntityName::to_string),
      ..Self::new(name, operation, magnitude)
    }
  }

  /// Describes the change and its source, as `×1.1 of ammo_ap` or `+1.5 of the holder`.
  pub(crate) fn describe(&self) -> String {
    let source: String = match (&self.item, &self.entity) {
      (Some(item), _) => format!("{} {}", item.id, item.name),
      (None, Some(entity)) => entity.clone(),
      (None, None) => String::from(match self.source {
        "timed_effects" => "timed effects",
        "damage_dealt" => "damage dealt (difficulty)",
        "wear" => "its wear",
        "weapon" => "the weapon",
        "holder" => "the holder",
        source => source,
      }),
    };
    // Four significant digits hide the error of adding floats and of turning radians into degrees.
    let magnitude: f32 = format!("{:.3e}", self.magnitude).parse().unwrap_or(self.magnitude);

    match self.operation {
      ModifierOperation::Add => format!("{magnitude:+} of {source}"),
      ModifierOperation::Multiply => format!("×{magnitude} of {source}"),
    }
  }

  /// Creates the reading of a source that is neither an item nor a round.
  const fn new(source: &'static str, operation: ModifierOperation, magnitude: f32) -> Self {
    Self {
      source,
      item: None,
      entity: None,
      operation,
      magnitude,
    }
  }
}
