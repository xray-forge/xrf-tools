/// Link from a patrol point to another of its patrol, with the weight a pick among several weighs it by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamePatrolLink {
  /// Index of the linked point in its patrol.
  pub to: u32,
  pub weight: f32,
}
