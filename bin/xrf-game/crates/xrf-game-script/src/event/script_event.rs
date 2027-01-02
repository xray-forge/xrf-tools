use std::sync::Arc;

use xrf_game_expression::ExpressionFieldValue;
use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_volumes::{VolumeEvent, VolumeEventKind};

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::logic_event::LogicEvent;

/// Event that script handlers hear, with what it tells. `subject` is whom or what it is about.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptEvent {
  /// Hit by `attacker`, with the power it had at the bone. A hit carries no direction yet.
  Hit {
    subject: ObjectId,
    attacker: ObjectId,
    amount: f32,
    bone: Option<String>,
  },
  /// Death, with who hit the subject last, if anyone.
  Death {
    subject: ObjectId,
    killer: Option<ObjectId>,
  },
  /// Shot by the subject, with the rounds left in the magazine.
  WeaponFired {
    subject: ObjectId,
    weapon: ObjectId,
    rounds: u16,
  },
  /// Jam of the subject's `weapon`.
  WeaponJammed { subject: ObjectId, weapon: ObjectId },
  /// Item that the subject came to hold.
  ItemAdded { subject: ObjectId, item: ObjectId },
  /// Item that the subject no longer holds. One used up is gone from the game.
  ItemRemoved { subject: ObjectId, item: ObjectId },
  /// Entry of the subject, a creature, into `volume`.
  VolumeEntered { subject: ObjectId, volume: ObjectId },
  /// Exit of the subject, a creature, from `volume`.
  VolumeExited { subject: ObjectId, volume: ObjectId },
  /// Jump of the subject.
  Jumped { subject: ObjectId },
  /// Landing of the subject, with its downward speed in m/s as it touched the ground.
  Landed { subject: ObjectId, speed: f32 },
  /// Hit on the subject that `handler` refused, with the power and bone it then had.
  HitRefused {
    subject: ObjectId,
    attacker: ObjectId,
    amount: f32,
    bone: Option<String>,
    handler: Arc<str>,
  },
  /// Event that a definition declares.
  Declared(LogicEvent),
}

impl ScriptEvent {
  /// Returns the events of `transfer`: the item leaving the one that carried it, then coming to the other. A move
  /// within what one carries has none.
  pub fn list_transfer(transfer: &ObjectTransfer) -> impl Iterator<Item = Self> {
    let ObjectTransfer {
      object: item, from, to, ..
    } = *transfer;
    let is_moved: bool = from != to;
    let removed: Option<Self> = from
      .filter(|_| is_moved)
      .map(|subject| Self::ItemRemoved { subject, item });
    let added: Option<Self> = to.filter(|_| is_moved).map(|subject| Self::ItemAdded { subject, item });

    removed.into_iter().chain(added)
  }

  /// Creates the event of `told`.
  pub fn of_volume(told: &VolumeEvent) -> Self {
    let VolumeEvent {
      creature: subject,
      volume,
      kind,
      ..
    } = *told;

    match kind {
      VolumeEventKind::Entered => Self::VolumeEntered { subject, volume },
      VolumeEventKind::Exited => Self::VolumeExited { subject, volume },
    }
  }

  /// Returns which of the game's own it is, or `None` for one that a definition declares.
  pub fn get_kind(&self) -> Option<ScriptEventKind> {
    Some(match self {
      Self::Hit { .. } => ScriptEventKind::Hit,
      Self::Death { .. } => ScriptEventKind::Death,
      Self::WeaponFired { .. } => ScriptEventKind::WeaponFired,
      Self::WeaponJammed { .. } => ScriptEventKind::WeaponJammed,
      Self::ItemAdded { .. } => ScriptEventKind::ItemAdded,
      Self::ItemRemoved { .. } => ScriptEventKind::ItemRemoved,
      Self::VolumeEntered { .. } => ScriptEventKind::VolumeEntered,
      Self::VolumeExited { .. } => ScriptEventKind::VolumeExited,
      Self::Jumped { .. } => ScriptEventKind::Jumped,
      Self::Landed { .. } => ScriptEventKind::Landed,
      Self::HitRefused { .. } => ScriptEventKind::HitRefused,
      Self::Declared(_) => return None,
    })
  }

  /// Returns whom or what it is about, if it says.
  pub fn get_subject(&self) -> Option<ObjectId> {
    match self {
      Self::Hit { subject, .. }
      | Self::Death { subject, .. }
      | Self::WeaponFired { subject, .. }
      | Self::WeaponJammed { subject, .. }
      | Self::ItemAdded { subject, .. }
      | Self::ItemRemoved { subject, .. }
      | Self::VolumeEntered { subject, .. }
      | Self::VolumeExited { subject, .. }
      | Self::Jumped { subject }
      | Self::Landed { subject, .. }
      | Self::HitRefused { subject, .. } => Some(*subject),
      Self::Declared(event) => event.fields.get_subject(),
    }
  }

  /// Returns the object whose subscriptions hear it: the volume for a creature that crosses its border, else the
  /// subject.
  pub(crate) fn get_hearer(&self) -> Option<ObjectId> {
    match self {
      Self::VolumeEntered { volume, .. } | Self::VolumeExited { volume, .. } => Some(*volume),
      _ => self.get_subject(),
    }
  }

  /// Returns the values of one of the game's own, in the order of [`ScriptEventKind::list_fields`]. A field that holds
  /// nothing is `None`.
  pub(crate) fn list_values(&self) -> Vec<Option<ExpressionFieldValue>> {
    let entity = |id: &ObjectId| Some(ExpressionFieldValue::Entity(*id));
    let number = |value: f32| Some(ExpressionFieldValue::Number(value));
    let text = |value: &str| Some(ExpressionFieldValue::Text(Arc::from(value)));

    match self {
      Self::Hit {
        subject,
        attacker,
        amount,
        bone,
      } => vec![
        entity(subject),
        entity(attacker),
        number(*amount),
        bone.as_deref().and_then(text),
      ],
      Self::Death { subject, killer } => vec![entity(subject), killer.as_ref().and_then(entity)],
      Self::WeaponFired {
        subject,
        weapon,
        rounds,
      } => vec![entity(subject), entity(weapon), number(f32::from(*rounds))],
      Self::WeaponJammed { subject, weapon } => vec![entity(subject), entity(weapon)],
      Self::ItemAdded { subject, item } | Self::ItemRemoved { subject, item } => vec![entity(subject), entity(item)],
      Self::VolumeEntered { subject, volume } | Self::VolumeExited { subject, volume } => {
        vec![entity(subject), entity(volume)]
      }
      Self::Jumped { subject } => vec![entity(subject)],
      Self::Landed { subject, speed } => vec![entity(subject), number(*speed)],
      Self::HitRefused {
        subject,
        attacker,
        amount,
        bone,
        handler,
      } => vec![
        entity(subject),
        entity(attacker),
        number(*amount),
        bone.as_deref().and_then(text),
        text(handler),
      ],
      Self::Declared(_) => Vec::new(),
    }
  }
}
