/// Model planted in one layer of a grass slot, and how densely.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderGrassLayer {
  /// Index of the model in the level's list, below [`crate::RenderGrassSlot::NO_MODEL`].
  pub model: u8,
  /// Density at the slot's corners, from none at 0 to full at [`crate::RenderGrassSlot::FULL`]: the corner at the
  /// lowest `x` and `z`, the next one along `x`, then the two along `z` from them.
  pub densities: [u8; 4],
}
