use std::time::Instant;

use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_work::GameLoadWork;

/// Load of the server, which holds the game until it settles: its work ended and its view released it, in either order.
/// A failed load lets the game go at once.
pub(crate) struct GameLoad<P: GameLoadParts> {
  pub(crate) id: GameLoadId,
  pub(crate) kind: GameLoadKind,
  /// Whether the view released the load.
  pub(crate) is_released: bool,
  /// Work still running; `None` once it ended.
  pub(crate) work: Option<GameLoadWork<P>>,
  pub(crate) started: Instant,
}

impl<P: GameLoadParts> GameLoad<P> {
  /// Creates the load `id` of `work`, begun now. A run with no view counts as having released it.
  pub(crate) fn new(id: GameLoadId, work: GameLoadWork<P>) -> Self {
    Self {
      id,
      kind: work.get_kind(),
      is_released: !P::HAS_VIEW,
      work: Some(work),
      started: Instant::now(),
    }
  }

  /// Returns whether the load no longer holds the game.
  pub(crate) fn is_settled(&self) -> bool {
    self.work.is_none() && self.is_released
  }
}
