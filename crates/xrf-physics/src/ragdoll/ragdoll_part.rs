use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::ragdoll::joint_range::JointRange;

/// Rigid part of a ragdoll as built: its pieces, its mass and its joint to its parent.
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollPart {
  /// Index of the part it hangs from, always an earlier one; `None` for the first part alone, the root.
  pub parent: Option<usize>,
  /// Solid pieces, in the part's own space.
  pub pieces: Vec<ObstaclePart>,
  /// Placement of the part's own space in the built pose. The joint to its parent is at its origin.
  pub place: ObstaclePlace,
  /// Mass in kilograms.
  pub mass: f32,
  /// Turning ranges against its parent about each of the part's own axes.
  pub ranges: [JointRange; 3],
  /// Index, 0 to 2, of the part's own axis that it lies along and twists about.
  pub twist: usize,
}
