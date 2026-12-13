use crate::view::game_view_target::GameViewTarget;

/// What the view follows, and how often it jumped by itself: a free camera stood elsewhere or left is a cut the loop
/// never sees, counted here so the drawn view tells it as it tells the actor's teleports.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameView {
  pub(crate) target: GameViewTarget,
  pub(crate) cuts: u64,
}
