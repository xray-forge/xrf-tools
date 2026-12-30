use serde::Serialize;

use crate::read::damage::game_damage_row::GameDamageRow;
use crate::read::damage::game_hit_place::GameHitPlace;

/// Table of what one hit of each damage type would do to a creature now, through all that protects it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDamageTableReport {
  /// Id of the creature, as `inspect` and `find` take it.
  pub(crate) object_id: u64,
  pub(crate) entity: String,
  /// Health of the creature now.
  pub(crate) health: f32,
  /// Bone the hit lands on; null for none.
  pub(crate) bone: Option<String>,
  /// Body zones that hold the bone, by name; none for a bone outside every zone.
  pub(crate) zones: Vec<String>,
  /// Power of the hit before any stage.
  pub(crate) power: f32,
  pub(crate) armor_piercing: f32,
  /// One row a damage type, in the order of the types.
  pub(crate) rows: Vec<GameDamageRow>,
}

impl GameDamageTableReport {
  /// Describes the creature and the hit, then one line a damage type.
  pub(crate) fn describe(&self) -> Vec<String> {
    let width: usize = self
      .rows
      .iter()
      .map(|row| row.describe_type().len())
      .max()
      .unwrap_or_default();
    let bone: String = self.bone.as_deref().map_or_else(
      || String::from("no bone"),
      |bone| GameHitPlace::describe(bone, &self.zones),
    );
    let mut lines: Vec<String> = vec![format!(
      "{} {} at health {:.3}, by one hit on {bone} of power {:.3} and piercing {:.3}",
      self.entity, self.object_id, self.health, self.power, self.armor_piercing
    )];

    lines.extend(self.rows.iter().map(|row| row.describe(width)));

    lines
  }
}
