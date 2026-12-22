use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::ragdoll::joint_range::JointRange;

/// One rigid part of a ragdoll as it is built: its pieces, its weight and how it hangs from its parent.
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollPart {
  /// The part it hangs from, by its index, always an earlier one; `None` for the root, which is the first alone.
  pub parent: Option<usize>,
  /// Its solid pieces in its own space.
  pub pieces: Vec<ObstaclePart>,
  /// Where its own space stands as the ragdoll is built. It hangs from its parent by its origin.
  pub place: ObstaclePlace,
  /// Kilograms.
  pub mass: f32,
  /// How far it turns against its parent about each of its own axes.
  pub ranges: [JointRange; 3],
  /// Which of its own axes, 0 to 2, it lies along and so twists about.
  pub twist: usize,
}
