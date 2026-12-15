use crate::view::game_view_target::GameViewTarget;

/// What the view follows, how often it jumped by itself, and the numbers of the cuts its drawn frames declared: a free
/// camera stood elsewhere or left is a cut the loop never sees, counted here so the drawn view tells it as it tells the
/// actor's teleports.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameView {
  pub(crate) target: GameViewTarget,
  pub(crate) cuts: u64,
  /// The number of the latest cut a drawn frame declared, counting up from 1 across every view and level, which the
  /// renderer tells back once drawn whole (`WorldHostView::cut`); 0 before any.
  pub(crate) declared: u64,
  /// The number of the cut declared for the latest load put in place; 0 before any.
  pub(crate) restored: u64,
}
