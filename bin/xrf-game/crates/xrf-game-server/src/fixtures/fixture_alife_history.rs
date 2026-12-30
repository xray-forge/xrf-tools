use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_objects::ObjectId;

use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::events::game_event_histories::GameEventHistories;

/// Creates the event of object `index` switching in `direction`.
pub fn switched(index: u32, direction: AlifeSwitchDirection) -> AlifeEvent {
  AlifeEvent::Switched {
    id: ObjectId::of_index(index),
    direction,
  }
}

/// Creates the histories of a game whose A-Life told [`history`] and nothing else changed.
pub fn histories() -> GameEventHistories {
  GameEventHistories {
    alife: history(),
    ..GameEventHistories::default()
  }
}

/// Creates a history with objects 1 and 2 online at tick 10, object 3 offline at tick 20 and object 4 online at tick
/// 30.
pub fn history() -> GameAlifeHistory {
  let mut history: GameAlifeHistory = GameAlifeHistory::default();

  history.keep(10, switched(1, AlifeSwitchDirection::Online));
  history.keep(10, switched(2, AlifeSwitchDirection::Online));
  history.keep(20, switched(3, AlifeSwitchDirection::Offline));
  history.keep(30, switched(4, AlifeSwitchDirection::Online));
  history
}
