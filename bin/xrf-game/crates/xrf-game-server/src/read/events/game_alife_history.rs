use xrf_game_alife::AlifeEvent;

use crate::read::events::game_event_history::GameEventHistory;

/// History of A-Life events. It holds an update that switches a whole large level online (1,550 objects).
pub type GameAlifeHistory = GameEventHistory<AlifeEvent, 5_000>;
