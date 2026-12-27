use xrf_game_objects::ObjectId;

use crate::callback::callback_kind::CallbackKind;

/// Event passed to a callback, with the arguments the engine passes after the object.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptEvent {
  /// Hit on the object (`eHit`): its power, the striker and the bone. A hit carries no direction yet.
  Hit {
    amount: f32,
    who: ObjectId,
    bone: Option<String>,
  },
  /// Death of the object (`eDeath`), with its killer when known.
  Death { killer: Option<ObjectId> },
  /// Shot by the holder (`eOnWeaponFired`), with the rounds left in the magazine.
  WeaponFired { weapon: ObjectId, rounds: u16 },
  /// Jam of the holder's `weapon` (`eOnWeaponJammed`).
  WeaponJammed { weapon: ObjectId },
}

impl ScriptEvent {
  /// Returns the callback kind of the event.
  pub(crate) fn get_kind(&self) -> CallbackKind {
    match self {
      Self::Hit { .. } => CallbackKind::Hit,
      Self::Death { .. } => CallbackKind::Death,
      Self::WeaponFired { .. } => CallbackKind::WeaponFired,
      Self::WeaponJammed { .. } => CallbackKind::WeaponJammed,
    }
  }
}
