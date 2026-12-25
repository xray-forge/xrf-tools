use xrf_game_definition::Definition;

/// A motion the hands and the weapon play together.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct HudMotionDefinition {
  /// The hands' motion. The hands' numbered ones of its name, 1 to 8, are its variants, one drawn each time.
  pub motion: String,
  /// The weapon model's motion; the hands' name where left out.
  pub item_motion: Option<String>,
  /// How many times its own rate it plays at.
  #[field(default = 1.0, above = 0)]
  pub speed: f32,
  /// How long before its end the weapon takes it as ended.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub early_end: f32,
}
