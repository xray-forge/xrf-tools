use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;

/// The hold that keeps one load unsettled: it settles once the server's part of the load ended and whoever shows the
/// load released it, in either order, since a view giving way after its wait releases before a slow load ends. A load
/// that fails ends its hold without either; a release naming another load is stale and changes nothing.
#[derive(Debug)]
pub(crate) struct GameLoadHold {
  load: GameLoadId,
  kind: GameLoadKind,
  /// Whether the server's part of the load ended.
  is_ended: bool,
  /// Whether whoever shows the load released it.
  is_released: bool,
}

impl GameLoadHold {
  /// Creates the hold of `load`, of `kind`, neither ended nor released.
  pub(crate) fn new(load: GameLoadId, kind: GameLoadKind) -> Self {
    Self {
      load,
      kind,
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

  /// Returns the load held.
  pub(crate) fn get_load(&self) -> GameLoadId {
    self.load
  }

  /// Returns the held load's kind.
  pub(crate) fn get_kind(&self) -> GameLoadKind {
    self.kind
  }

  fn is_settled(&self) -> bool {
    self.is_ended && self.is_released
  }
}
