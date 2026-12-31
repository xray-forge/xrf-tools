use serde::{Deserialize, Serialize};

/// Hits `creature`, a raw id, with no weapon and no push. The hit passes every stage that weakens one in play.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameHitCommand {
  pub creature: u64,
  /// Name of the damage type.
  pub damage_type: String,
  /// Power before any stage, above 0.
  pub power: f32,
  /// Piercing against armour, at least 0.
  pub armor_piercing: f32,
  /// Name of the bone hit; `None` for a hit on no bone.
  pub bone: Option<String>,
  /// Raw id of the object that the hit counts as dealt by; the creature itself when `None`, as in a fall.
  pub attacker: Option<u64>,
}
