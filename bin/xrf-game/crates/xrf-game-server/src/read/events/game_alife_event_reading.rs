use serde::Serialize;
use xrf_game_alife::AlifeEvent;
use xrf_game_hooks::ObjectEvent;
use xrf_game_objects::ObjectId;

use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
use crate::read::events::game_history_event::GameHistoryEvent;
use crate::read::game_id_number::GameIdNumber;

/// A-Life event as agents, panels and the console show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeEventReading {
  pub tick: u64,
  /// Id of the object, as `inspect` and `find` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub object_id: ObjectId,
  #[serde(flatten)]
  pub kind: GameAlifeEventKindReading,
}

impl GameAlifeEventReading {
  /// Creates the reading of the event `told`.
  pub(crate) fn of(told: &GameHistoryEvent<AlifeEvent>) -> Self {
    Self {
      tick: told.tick,
      object_id: told.event.get_object(),
      kind: GameAlifeEventKindReading::of(&told.event),
    }
  }

  /// Describes the event as a console line, as `Tick 101: 7 switched online`.
  pub(crate) fn describe(&self) -> String {
    format!("Tick {}: {} {}", self.tick, self.object_id, self.kind.describe())
  }
}
