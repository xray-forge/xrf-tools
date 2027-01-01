/// Revision of what one frame of the loop draws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameDrawnRevision {
  pub(crate) tick: u64,
  /// Count of restores (`LoopFrame::restores`) at the frame, as a loaded save may repeat a tick.
  pub(crate) restores: u64,
  pub(crate) revision: u64,
}
