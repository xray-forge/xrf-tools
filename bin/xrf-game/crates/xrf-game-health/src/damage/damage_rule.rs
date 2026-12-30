use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeId;

use crate::definition::armor_rule::ArmorRule;

/// Damage type as health takes its hits: what weakens one, and what it does.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DamageRule {
  /// Id of the type, which is its place in the table.
  #[serde(skip)]
  pub id: DamageTypeId,
  /// Name of the type, by which immunities and armour give their values.
  pub name: String,
  /// Rule by which armour answers it.
  pub armor: ArmorRule,
  /// Share of its protection that armour with the rule `flat` takes from the power.
  pub armor_share: f32,
  /// Whether its power takes health.
  pub takes_health: bool,
  /// Whether its power takes stamina.
  pub takes_stamina: bool,
  /// Attribute that its power adds to.
  #[serde(skip)]
  pub fills: Option<AttributeId>,
  /// Whether the bone hit scales the health it takes.
  pub is_bone_scaled: bool,
  /// Whether it opens a wound, unless the hide stops it.
  pub opens_wound: bool,
  /// Attribute whose modifiers change a creature's immunity to it.
  #[serde(skip)]
  pub immunity: Option<AttributeId>,
  /// Attribute whose modifiers take power off it, before the immunity.
  #[serde(skip)]
  pub protection: Option<AttributeId>,
}
