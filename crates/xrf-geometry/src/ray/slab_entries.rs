/// Where a ray enters each of eight boxes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SlabEntries {
  /// The boxes the ray reaches, a bit each from the lowest.
  pub(crate) reached: u8,
  /// How far along the ray it enters each box, 0 from inside; of no meaning for a box it does not reach.
  pub(crate) distances: [f32; 8],
}
