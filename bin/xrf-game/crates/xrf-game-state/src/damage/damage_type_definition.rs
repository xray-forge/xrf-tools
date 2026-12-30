use serde::Serialize;
use xrf_game_attributes::AttributeName;
use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::ArmorRule;
use xrf_game_movement::HitPush;

/// Damage type: what a hit of it does to a creature, and what weakens it.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = DamageTypeKind)]
pub struct DamageTypeDefinition {
  /// Place among the types: lists show them by it, and a wound adds up its sizes by it. Types of one place go by name.
  pub order: u32,
  /// Damage type that this one is a sort of, as frost may be of burn. What immunities and armour give for that type
  /// holds for this one where they do not name it, and modifiers of that type change this one too. The other fields are
  /// never taken from it.
  pub derives_from: Option<DefinitionReference<DamageTypeKind>>,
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
  /// Attribute that its power adds to: `satiety`, `radiation` or `alcohol`, the only ones a creature holds an amount
  /// of.
  pub fills: Option<AttributeName>,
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
