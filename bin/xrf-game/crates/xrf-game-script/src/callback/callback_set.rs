use xrf_game_archive::Archived;

use crate::callback::callback_kind::CallbackKind;

/// The callback kinds a script set on one object (`set_callback` with a function), one bit per kind by its place in
/// `ECallbackType`'s order. The functions themselves live outside the state, so a save keeps only their kinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct CallbackSet {
  bits: u64,
}

impl CallbackSet {
  /// Returns whether a callback of `kind` is set.
  pub fn contains(self, kind: CallbackKind) -> bool {
    self.bits & Self::get_bit(kind) != 0
  }

  /// Sets `kind`.
  pub fn insert(&mut self, kind: CallbackKind) {
    self.bits |= Self::get_bit(kind);
  }

  /// Clears `kind` (`set_callback` with no function).
  pub fn remove(&mut self, kind: CallbackKind) {
    self.bits &= !Self::get_bit(kind);
  }

  pub fn is_empty(self) -> bool {
    self.bits == 0
  }

  /// Returns every kind set, in `ECallbackType`'s order.
  pub fn iter(self) -> impl Iterator<Item = CallbackKind> {
    CallbackKind::ALL.into_iter().filter(move |kind| self.contains(*kind))
  }

  fn get_bit(kind: CallbackKind) -> u64 {
    1 << kind.get_index()
  }
}
