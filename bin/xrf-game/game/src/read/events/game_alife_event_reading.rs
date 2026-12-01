use serde::Serialize;
use xrf_game_alife::AlifeEvent;
use xrf_game_hooks::ObjectEvent;
use xrf_game_loop::LoopEvent;
use xrf_game_objects::ObjectId;

use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
use crate::read::game_id_number::GameIdNumber;

/// One event A-Life told, as every reader of the history shows it: the tick whose step told it, the object it is
/// about, and its kind with what that carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeEventReading {
  pub tick: u64,
  /// The object's id, as `inspect` and `find` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub object_id: ObjectId,
  #[serde(flatten)]
  pub kind: GameAlifeEventKindReading,
}

impl GameAlifeEventReading {
  /// `told` as it is read.
  pub(crate) fn of(told: &LoopEvent<AlifeEvent>) -> Self {
    Self {
      tick: told.tick,
      object_id: told.event.get_object(),
      kind: GameAlifeEventKindReading::of(&told.event),
    }
  }

  /// The console's line for it: `Tick 101: 7 switched online`.
  pub(crate) fn describe(&self) -> String {
    format!("Tick {}: {} {}", self.tick, self.object_id, self.kind.describe())
  }
}
