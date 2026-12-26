/// Link from one point of a patrol to another, with its weight in a choice among several.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamePatrolLink {
  /// Index of the linked point in the patrol.
  pub to: u32,
  pub weight: f32,
}
