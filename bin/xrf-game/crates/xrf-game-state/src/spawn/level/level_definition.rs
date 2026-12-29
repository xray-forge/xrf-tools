use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

use crate::spawn::level::level_kind::LevelKind;
use crate::spawn::level::level_link_definition::LevelLinkDefinition;

/// Level of the game's world. Its graph, which creatures walk while the player is far, is the built file
/// `definitions/levels/<level>.graph`.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = LevelKind)]
pub struct LevelDefinition {
  /// Place of the level's origin in the space that all levels share, by which distances between levels are measured.
  /// The space's own origin without one.
  #[field(unit = "metres")]
  pub offset: Option<Vec3>,
  /// Ways from the level to others, for creatures that the player is far from. Each leads one way only, so the other
  /// level has its own back.
  pub links: Vec<LevelLinkDefinition>,
}
