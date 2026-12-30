use crate::read::events::game_effect_change::GameEffectChange;
use crate::read::events::game_event_history::GameEventHistory;

/// History of the changes of effects on creatures.
pub type GameEffectHistory = GameEventHistory<GameEffectChange, 1_000>;
