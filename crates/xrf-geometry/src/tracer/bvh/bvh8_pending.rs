/// A binary node whose children a wide node still has to take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bvh8Pending {
  /// Index of the binary node.
  pub(crate) binary: u32,
  /// Index of the wide node.
  pub(crate) place: usize,
}
