use xrf_game_definition::{Definition, DefinitionReference};
use xrf_math::glam::Vec3;

use crate::spawn::level::level_kind::LevelKind;

/// Way from a level to another. It joins the vertices of the two levels' graphs that are nearest to its two ends.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct LevelLinkDefinition {
  /// Place where it leaves the level.
  #[field(unit = "metres")]
  pub position: Vec3,
  /// Level it leads to.
  pub level: DefinitionReference<LevelKind>,
  /// Place on that level where it arrives.
  #[field(unit = "metres")]
  pub arrival: Vec3,
  /// Length of the way.
  #[field(unit = "metres", min = 0)]
  pub distance: f32,
}
