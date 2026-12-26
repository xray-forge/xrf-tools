use xrf_game_definition::Definition;

use crate::creature::creature_body_kind::CreatureBodyKind;

/// The body creatures of a sort stand, are met and are thrown in: an upright capsule and its mass. xray16: the first
/// `ph_box` of a `CPHSimpleCharacter`.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CreatureBodyKind)]
pub struct CreatureBodyDefinition {
  /// How tall it is, no less than twice its radius.
  #[field(above = 0, unit = "metres")]
  pub height: f32,
  /// Half its width.
  #[field(above = 0, unit = "metres")]
  pub radius: f32,
  /// How high its middle is over the creature's feet; without it, half its height, so it stands on them.
  #[field(min = 0, unit = "metres")]
  pub center_height: Option<f32>,
  /// How heavy it is.
  #[field(above = 0, unit = "kilograms")]
  pub mass: f32,
  /// The least speed a blast must give it to knock it down.
  #[field(default = 0.8, min = 0, unit = "metres a second")]
  pub knockdown_speed: f32,
  /// How many times harder than it struck the hit that kills it moves it.
  #[field(default = 6.0, min = 0)]
  pub killing_impulse_factor: f32,
}
