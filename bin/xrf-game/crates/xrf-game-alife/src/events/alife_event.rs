use xrf_game_hooks::ObjectEvent;
use xrf_game_objects::ObjectId;

use crate::switch::alife_switch_direction::AlifeSwitchDirection;

/// A-Life step event, sent to `alife.on_switched`, then queued for presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlifeEvent {
  /// Object `id` went online or offline, with its holder or squad, if any (`on_switch_online`, `on_switch_offline`).
  Switched {
    id: ObjectId,
    direction: AlifeSwitchDirection,
  },
}

impl ObjectEvent for AlifeEvent {
  fn get_object(&self) -> ObjectId {
    match self {
      Self::Switched { id, .. } => *id,
    }
  }
}
