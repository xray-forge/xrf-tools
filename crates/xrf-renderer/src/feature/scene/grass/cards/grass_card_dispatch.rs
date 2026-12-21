/// How many invocations standing the cards dispatches (`GrassPass::record_cards`): laying them out, one a window cell
/// to count its tufts' triangles, one a triangle of the room to clear and one a tuft of the window to name its
/// triangles' tuft, then one a triangle of the room to stand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrassCardDispatch {
  /// Whether the cards are laid out anew, or stood in their last layout.
  pub is_laid_out: bool,
  /// Whether laying them out clears the room, or only the cascades draw the cards.
  pub is_cleared: bool,
  pub cells: u32,
  pub triangles: u32,
  pub tufts: u32,
}
