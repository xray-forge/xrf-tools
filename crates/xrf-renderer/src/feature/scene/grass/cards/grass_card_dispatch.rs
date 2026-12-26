/// Dispatch sizes of the cards' passes (`GrassPass::record_cards`), in threads: window cells to count, tufts of the
/// window to expand, and triangles of the capacity to clear and to write.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrassCardDispatch {
  /// Whether the cards are laid out anew instead of written into their last layout.
  pub is_laid_out: bool,
  /// Whether the layout clears the whole capacity, unneeded when only the cascades draw the cards.
  pub is_cleared: bool,
  pub cells: u32,
  pub triangles: u32,
  pub tufts: u32,
}
