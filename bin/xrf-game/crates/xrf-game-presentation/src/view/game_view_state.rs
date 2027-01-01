use crate::view::game_view_target::GameViewTarget;

/// View target with the counts of its own jumps and of the cuts its frames declared.
///
/// Placing or leaving the free camera is a cut the loop never sees, so it is counted here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameViewState {
  pub(crate) target: GameViewTarget,
  pub(crate) cuts: u64,
  /// Number of the latest declared cut, counted from 1 across every level; 0 before any.
  ///
  /// The renderer reports it back once the cut is drawn whole (`WorldHostView::cut`).
  pub(crate) declared: u64,
  /// Number of the cut declared for the latest restored save; 0 before any.
  pub(crate) restored: u64,
}
