use crate::read::events::game_damage_taken::GameDamageTaken;
use crate::read::events::game_event_history::GameEventHistory;

/// History of the hits that creatures took.
pub type GameDamageHistory = GameEventHistory<GameDamageTaken, 1_000>;
