/// How many invocations standing the cards dispatches (`GrassPass::record_cards`): laying them out, one a window cell
/// to count its tufts' triangles and one a triangle of the room to clear (none where only the cascades draw the cards),
/// then one a tuft of the window to write.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrassCardDispatch {
  /// Whether the cards are laid out anew, or stood in their last layout.
  pub is_laid_out: bool,
  pub cells: u32,
  pub triangles: u32,
  pub tufts: u32,
}
