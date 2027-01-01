use xrf_game_objects::ObjectId;

use crate::switch::alife_switch_direction::AlifeSwitchDirection;

/// Event of an A-Life step, sent to `alife.on_switched` and then queued for presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlifeEvent {
  /// Object `id` went online or offline, by itself or with its holder or squad (`on_switch_online`,
  /// `on_switch_offline`).
  Switched {
    id: ObjectId,
    direction: AlifeSwitchDirection,
  },
}

impl AlifeEvent {
  /// Returns the object the event is about.
  pub fn get_object(&self) -> ObjectId {
    match self {
      Self::Switched { id, .. } => *id,
    }
  }
}
