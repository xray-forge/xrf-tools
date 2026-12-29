use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

/// Ladder that a placed object is: a box around its center. The longest side is the run, the middle one the width and
/// the shortest the thickness, whose axis points toward the climber.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct LadderPart {
  /// Whole sides along the object's own axes. A ladder thinner than 0.4 metres grows to that at its back.
  #[field(min = 0, unit = "metres")]
  pub size: Vec3,
}
