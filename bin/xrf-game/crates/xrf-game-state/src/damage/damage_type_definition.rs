use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::Definition;
use xrf_game_health::ArmorRule;
use xrf_game_movement::HitPush;

/// Damage type: what a hit of it does to a creature, and what weakens it.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = DamageTypeKind)]
pub struct DamageTypeDefinition {
  /// Place among the types: lists show them by it, and a wound adds up its sizes by it. Types of one place go by name.
  pub order: u32,
  /// Rule by which armour answers it.
  pub armor: ArmorRule,
  /// Share of its protection that armour with the rule `flat` takes from the power.
  #[field(default = 1.0, min = 0)]
  pub armor_share: f32,
  /// Whether its power takes health.
  #[field(default = true)]
  pub takes_health: bool,
  /// Whether its power takes stamina.
  #[field(default = true)]
  pub takes_stamina: bool,
  /// Attribute that its power adds to, one that every creature holds an amount of: `satiety`, `radiation` or
  /// `alcohol`.
  pub fills: Option<AttributeId>,
  /// Whether the bone hit scales the health it takes.
  #[field(default = false)]
  pub is_bone_scaled: bool,
  /// Whether it opens a wound, unless the skin stops it.
  #[field(default = false)]
  pub opens_wound: bool,
  /// Whether it stops the player who stands on the ground.
  #[field(default = false)]
  pub stops_player: bool,
  /// Push that it gives the body it hits.
  pub push: HitPush,
}
