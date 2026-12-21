use xrf_game_objects::ObjectId;
use xrf_game_script::CallbackKind;

/// What an event callback is told, by its kind, with the arguments the engine passes after the object it fires on.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptEvent {
  /// The object took a hit (`eHit`): its power, who struck and on which bone. A hit carries no direction yet.
  Hit {
    amount: f32,
    who: ObjectId,
    bone: Option<String>,
  },
  /// The object died (`eDeath`), killed by `killer` where known.
  Death { killer: Option<ObjectId> },
  /// The holder fired `weapon`, leaving `rounds` in its magazine (`eOnWeaponFired`).
  WeaponFired { weapon: ObjectId, rounds: u16 },
  /// The holder's `weapon` jammed (`eOnWeaponJammed`).
  WeaponJammed { weapon: ObjectId },
}

impl ScriptEvent {
  /// Returns the callback kind the event fires.
  pub(crate) fn get_kind(&self) -> CallbackKind {
    match self {
      Self::Hit { .. } => CallbackKind::Hit,
      Self::Death { .. } => CallbackKind::Death,
      Self::WeaponFired { .. } => CallbackKind::WeaponFired,
      Self::WeaponJammed { .. } => CallbackKind::WeaponJammed,
    }
  }
}
