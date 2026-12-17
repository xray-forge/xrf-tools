/// A binary node whose children a wide node is still to take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bvh8Pending {
  /// The binary node, by its place.
  pub(crate) binary: u32,
  /// The wide node's place.
  pub(crate) place: usize,
}
