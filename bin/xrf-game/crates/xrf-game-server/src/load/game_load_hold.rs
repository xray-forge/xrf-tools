use crate::load::game_load_id::GameLoadId;

/// The hold that keeps one load unsettled: it settles once the server's part of the load ended and whoever shows the
/// load released it, in either order, since a view giving way after its wait releases before a slow load ends. A load
/// that fails ends its hold without either; a release naming another load is stale and changes nothing.
#[derive(Debug)]
pub(crate) struct GameLoadHold {
  load: GameLoadId,
  /// Whether the server's part of the load ended.
  is_ended: bool,
  /// Whether whoever shows the load released it.
  is_released: bool,
}

impl GameLoadHold {
  /// Creates the hold of `load`, neither ended nor released.
  pub(crate) fn new(load: GameLoadId) -> Self {
    Self {
      load,
      is_ended: false,
      is_released: false,
    }
  }

  /// Ends the server's part of the load; returns whether the load settled.
  pub(crate) fn end(&mut self) -> bool {
    self.is_ended = true;
    self.is_settled()
  }

  /// Releases the hold of `load`, ignored when it names another load; returns whether the load settled.
  pub(crate) fn release(&mut self, load: GameLoadId) -> bool {
    if load == self.load {
      self.is_released = true;
    }

    self.is_settled()
  }

  fn is_settled(&self) -> bool {
    self.is_ended && self.is_released
  }
}
