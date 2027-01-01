use std::sync::Arc;

use xrf_game_objects::ObjectId;

use crate::event::script_event_kind::ScriptEventKind;

/// Event of an object, with the arguments the engine passes a callback after the object.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptEvent {
  /// Hit on the object (`eHit`): its power, the striker and the bone. A hit carries no direction yet.
  Hit {
    amount: f32,
    who: ObjectId,
    bone: Option<String>,
  },
  /// Death of the object (`eDeath`), with who hit it last, if anyone.
  Death { killer: Option<ObjectId> },
  /// Shot by the holder (`eOnWeaponFired`), with the rounds left in the magazine.
  WeaponFired { weapon: ObjectId, rounds: u16 },
  /// Jam of the holder's `weapon` (`eOnWeaponJammed`).
  WeaponJammed { weapon: ObjectId },
  /// Item that the holder came to hold (`eOnItemTake`).
  ItemAdded { item: ObjectId },
  /// Item that the holder no longer holds (`eOnItemDrop`). One used up is gone from the game.
  ItemRemoved { item: ObjectId },
  /// Creature that entered the volume (`eZoneEnter`).
  VolumeEntered { who: ObjectId },
  /// Creature that exited the volume (`eZoneExit`).
  VolumeExited { who: ObjectId },
  /// Jump of the creature.
  Jumped,
  /// Landing of the creature, with its downward speed in m/s as it touched the ground.
  Landed { speed: f32 },
  /// Hit on the object that the handler named refused, with the power and bone it then had.
  HitRefused {
    amount: f32,
    who: ObjectId,
    bone: Option<String>,
    handler: Arc<str>,
  },
}

impl ScriptEvent {
  pub fn get_kind(&self) -> ScriptEventKind {
    match self {
      Self::Hit { .. } => ScriptEventKind::Hit,
      Self::Death { .. } => ScriptEventKind::Death,
      Self::WeaponFired { .. } => ScriptEventKind::WeaponFired,
      Self::WeaponJammed { .. } => ScriptEventKind::WeaponJammed,
      Self::ItemAdded { .. } => ScriptEventKind::ItemAdded,
      Self::ItemRemoved { .. } => ScriptEventKind::ItemRemoved,
      Self::VolumeEntered { .. } => ScriptEventKind::VolumeEntered,
      Self::VolumeExited { .. } => ScriptEventKind::VolumeExited,
      Self::Jumped => ScriptEventKind::Jumped,
      Self::Landed { .. } => ScriptEventKind::Landed,
      Self::HitRefused { .. } => ScriptEventKind::HitRefused,
    }
  }
}
