use serde::Serialize;

use crate::read::damage::game_harm_reading::GameHarmReading;

/// Row of the damage table: what a hit of one damage type would do to the creature.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDamageRow {
  pub(crate) damage_type: String,
  #[serde(flatten)]
  pub(crate) harm: GameHarmReading,
  /// Number of such hits that take all of its health, each weighed alike: without the wear of its armour, its wounds
  /// and its last chance. Null when they take none, and for the dead.
  pub(crate) hits_to_kill: Option<u32>,
}

impl GameDamageRow {
  /// Returns the number of hits of `lost` that take all of `health`.
  pub(crate) fn count_hits(health: f32, lost: f32) -> Option<u32> {
    (health > 0.0 && lost > 0.0).then(|| (health / lost).ceil() as u32)
  }

  /// Describes the row on one line, with the type's name padded to `width`.
  pub(crate) fn describe(&self, width: usize) -> String {
    let hits: String = match self.hits_to_kill {
      Some(1) => String::from("; 1 hit kills"),
      Some(count) => format!("; {count} hits kill"),
      None => String::new(),
    };

    format!("{:<width$}{}{hits}", self.damage_type, self.harm.describe())
  }
}
