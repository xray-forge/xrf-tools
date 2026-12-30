use serde::Serialize;

use crate::read::events::game_effect_change::GameEffectChange;
use crate::read::events::game_history_event::GameHistoryEvent;

/// Change of an effect with its tick, as agents and the console show it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEffectEventReading {
  pub(crate) tick: u64,
  #[serde(flatten)]
  pub(crate) change: GameEffectChange,
}

impl GameEffectEventReading {
  /// Creates the reading of the change `told`.
  pub(crate) fn of(told: &GameHistoryEvent<GameEffectChange>) -> Self {
    Self {
      tick: told.tick,
      change: told.event.clone(),
    }
  }

  /// Describes the change as a console line, as `Tick 101: 7 applied vodka_drunk, by item 812 vodka`.
  pub(crate) fn describe(&self) -> String {
    let GameEffectChange {
      object_id,
      kind,
      effect,
      source,
    } = &self.change;

    format!(
      "Tick {}: {object_id} {kind} {effect}, by {}",
      self.tick,
      source.describe()
    )
  }
}
