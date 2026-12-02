use serde::Serialize;
use xrf_game_alife::AlifeEvent;
use xrf_game_hooks::ObjectEvent;
use xrf_game_loop::LoopEvent;
use xrf_game_objects::ObjectId;

use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
use crate::read::game_id_number::GameIdNumber;

/// A-Life event as every history reader shows it: tick, object and kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeEventReading {
  pub tick: u64,
  /// Object id, as `inspect` and `find` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub object_id: ObjectId,
  #[serde(flatten)]
  pub kind: GameAlifeEventKindReading,
}

impl GameAlifeEventReading {
  /// Creates the reading of `told`.
  pub(crate) fn of(told: &LoopEvent<AlifeEvent>) -> Self {
    Self {
      tick: told.tick,
      object_id: told.event.get_object(),
      kind: GameAlifeEventKindReading::of(&told.event),
    }
  }

  /// Describes the event as a console line: `Tick 101: 7 switched online`.
  pub(crate) fn describe(&self) -> String {
    format!("Tick {}: {} {}", self.tick, self.object_id, self.kind.describe())
  }
}
