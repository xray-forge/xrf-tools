use std::time::Instant;

use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_work::GameLoadWork;

/// One load of the server's, which holds the game until it settles: once the server's work of it ended and whoever
/// shows it released it, in either order, since a view giving way after its wait releases before a slow load ends. A
/// load that fails lets the game go without either.
pub(crate) struct GameLoad<P: GameLoadParts> {
  pub(crate) id: GameLoadId,
  pub(crate) kind: GameLoadKind,
  /// Whether whoever shows the load released it.
  pub(crate) is_released: bool,
  /// The server's work still running; `None` once it ended.
  pub(crate) work: Option<GameLoadWork<P>>,
  pub(crate) started: Instant,
}

impl<P: GameLoadParts> GameLoad<P> {
  /// Creates the load `id` of `work` just begun. A run with no view shows no load, so it has none to release.
  pub(crate) fn new(id: GameLoadId, work: GameLoadWork<P>) -> Self {
    Self {
      id,
      kind: work.get_kind(),
      is_released: !P::HAS_VIEW,
      work: Some(work),
      started: Instant::now(),
    }
  }

  /// Returns whether the load holds the game no longer.
  pub(crate) fn is_settled(&self) -> bool {
    self.work.is_none() && self.is_released
  }
}
