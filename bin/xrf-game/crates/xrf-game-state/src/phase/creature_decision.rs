use xrf_game_behaviour::HitReaction;
use xrf_game_navigation::MoveRequest;
use xrf_game_objects::ObjectId;

/// What a living creature that moves by its own mind does this tick. It is decided once, before the systems that plan
/// its path and write its intent, and never kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CreatureDecision {
  pub(crate) creature: ObjectId,
  /// Move of its strongest source; `None` when nothing moves it.
  pub(crate) request: Option<MoveRequest>,
  /// Reaction to a hit, which holds it in place and turns it.
  pub(crate) reaction: Option<HitReaction>,
}
