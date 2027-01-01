use xrf_game_serialization::StateSerialize;

use crate::event::script_event_kind::ScriptEventKind;

/// Events a script set a callback for on one object (`set_callback` with a function), one bit each in the order
/// [`ScriptEventKind`] declares them.
///
/// The functions live outside the state, so a save keeps only which events have one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct CallbackSet {
  bits: u64,
}

impl CallbackSet {
  /// Returns whether a callback of `kind` is set.
  pub fn contains(self, kind: ScriptEventKind) -> bool {
    self.bits & Self::get_bit(kind) != 0
  }

  /// Sets `kind`.
  pub fn insert(&mut self, kind: ScriptEventKind) {
    self.bits |= Self::get_bit(kind);
  }

  /// Clears `kind` (`set_callback` with no function).
  pub fn remove(&mut self, kind: ScriptEventKind) {
    self.bits &= !Self::get_bit(kind);
  }

  pub fn is_empty(self) -> bool {
    self.bits == 0
  }

  fn get_bit(kind: ScriptEventKind) -> u64 {
    1 << kind as u8
  }
}
