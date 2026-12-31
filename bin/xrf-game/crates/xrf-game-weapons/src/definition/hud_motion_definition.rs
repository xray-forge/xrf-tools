use xrf_game_definition::Definition;

/// Motion the hands and the weapon play together.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct HudMotionDefinition {
  /// Motion of the hands. Hands motions with the same name and a number from 1 to 8 are variants, one drawn each time.
  pub motion: String,
  /// Motion of the weapon model. Defaults to the name of the hands' motion. A model that lacks it plays its `idle`.
  pub item_motion: Option<String>,
  /// Factor on the motion's own rate.
  #[field(default = 1.0, above = 0)]
  pub speed: f32,
  /// Time before the motion's end at which the weapon treats it as ended.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub early_end: f32,
}
