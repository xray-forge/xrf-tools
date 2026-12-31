use xrf_game_definition::Definition;
use xrf_game_graph::GamePatrolPoint;
use xrf_math::glam::Vec3;

/// Point of a patrol.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct PatrolPointDefinition {
  /// Position in the level.
  #[field(unit = "metres")]
  pub position: Vec3,
  /// Points it leads to, by their numbers. A walker goes on to any of them but the one it came from.
  pub links: Vec<u32>,
  /// Weights by which a walker takes each of the links, in the order of `links`. Without them all are alike.
  #[field(min = 0)]
  pub link_weights: Vec<f32>,
  /// Name that scripts read what to do there from, such as `wp00|a=guard`.
  pub name: Option<String>,
  /// Numbers that pair it with points of another patrol that have one of them: a guard's `_walk` point with those of
  /// its `_look` patrol to look at from there.
  #[field(max = 31)]
  pub flags: Vec<u32>,
}

impl PatrolPointDefinition {
  /// Weight of a link that is given none.
  pub const DEFAULT_WEIGHT: f32 = 1.0;

  pub(crate) fn create_point(&self) -> GamePatrolPoint {
    GamePatrolPoint {
      position: self.position,
      name: self.name.clone(),
      flags: self.flags.iter().fold(0, |flags, flag| flags | (1 << flag)),
    }
  }
}
