/// A ray's entries into eight boxes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SlabEntries {
  /// Boxes the ray reaches, one bit each from the lowest.
  pub(crate) reached: u8,
  /// Distance along the ray at which it enters each box, 0 from inside; meaningless for a box it does not reach.
  pub(crate) distances: [f32; 8],
}
