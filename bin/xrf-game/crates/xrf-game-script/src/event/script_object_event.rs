use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_volumes::{VolumeEvent, VolumeEventKind};

use crate::event::script_event::ScriptEvent;

/// Script event with the object it fires on: the volume for a creature that crosses its border, else the subject.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptObjectEvent {
  pub object: ObjectId,
  pub event: ScriptEvent,
}

impl ScriptObjectEvent {
  /// Returns the events of `transfer`: the item leaving the one that held it, then coming to the other.
  pub fn list_transfer(transfer: &ObjectTransfer) -> impl Iterator<Item = Self> {
    let ObjectTransfer {
      object: item, from, to, ..
    } = *transfer;
    let removed: Option<Self> = from.map(|object| Self {
      object,
      event: ScriptEvent::ItemRemoved { item },
    });
    let added: Option<Self> = to.map(|object| Self {
      object,
      event: ScriptEvent::ItemAdded { item },
    });

    removed.into_iter().chain(added)
  }

  /// Creates the event of `told`.
  pub fn of_volume(told: &VolumeEvent) -> Self {
    let VolumeEvent {
      creature: who,
      volume,
      kind,
      ..
    } = *told;

    Self {
      object: volume,
      event: match kind {
        VolumeEventKind::Entered => ScriptEvent::VolumeEntered { who },
        VolumeEventKind::Exited => ScriptEvent::VolumeExited { who },
      },
    }
  }

  /// Returns the entities it concerns, in the order of [`ScriptEventKind::get_role_names`]. One that is not there is
  /// `None`.
  ///
  /// [`ScriptEventKind::get_role_names`]: crate::ScriptEventKind::get_role_names
  pub(crate) fn get_entities(&self) -> [Option<ObjectId>; 2] {
    let object: Option<ObjectId> = Some(self.object);

    match self.event {
      ScriptEvent::Hit { who, .. } => [object, Some(who)],
      ScriptEvent::Death { killer } => [object, killer],
      ScriptEvent::ItemAdded { item } | ScriptEvent::ItemRemoved { item } => [object, Some(item)],
      ScriptEvent::VolumeEntered { who } | ScriptEvent::VolumeExited { who } => [Some(who), object],
      ScriptEvent::WeaponFired { .. } | ScriptEvent::WeaponJammed { .. } => [object, None],
    }
  }
}
