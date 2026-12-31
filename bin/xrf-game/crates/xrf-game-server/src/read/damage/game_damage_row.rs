use serde::Serialize;

use crate::read::damage::game_harm_reading::GameHarmReading;

/// Row of the damage table: what a hit of one damage type would do to the creature.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDamageRow {
  pub(crate) damage_type: String,
  /// Damage type it derives from, whose protections hold for it too; null for none.
  pub(crate) derives_from: Option<String>,
  #[serde(flatten)]
  pub(crate) harm: GameHarmReading,
  /// Number of such hits that take all of its health, each weighed alike: without the wear of its armour, its wounds
  /// and its last chance. Null when they take none, and for the dead.
  pub(crate) hits_to_kill: Option<u32>,
}

impl GameDamageRow {
  /// Describes the type with the one it derives from, as `frost (burn)`.
  pub(crate) fn describe_type(&self) -> String {
    match &self.derives_from {
      Some(base) => format!("{} ({base})", self.damage_type),
      None => self.damage_type.clone(),
    }
  }

  /// Describes the row on one line, with the type padded to `width`.
  pub(crate) fn describe(&self, width: usize) -> String {
    let hits: String = match self.hits_to_kill {
      Some(1) => String::from("; 1 hit kills"),
      Some(count) => format!("; {count} hits kill"),
      None => String::new(),
    };

    format!("{:<width$}{}{hits}", self.describe_type(), self.harm.describe())
  }
}
