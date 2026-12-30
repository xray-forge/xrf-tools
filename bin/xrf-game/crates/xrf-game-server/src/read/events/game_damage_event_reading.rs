use serde::Serialize;

use crate::read::events::game_damage_taken::GameDamageTaken;
use crate::read::events::game_history_event::GameHistoryEvent;

/// Hit that a creature took with its tick, as agents, the console and the inspector show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDamageEventReading {
  pub(crate) tick: u64,
  #[serde(flatten)]
  pub(crate) taken: GameDamageTaken,
}

impl GameDamageEventReading {
  /// Creates the reading of the hit `told`.
  pub(crate) fn of(told: &GameHistoryEvent<GameDamageTaken>) -> Self {
    Self {
      tick: told.tick,
      taken: told.event.clone(),
    }
  }

  /// Describes the hit as a console line.
  pub fn describe(&self) -> String {
    format!("Tick {}: {}", self.tick, self.taken.describe())
  }

  /// Describes the hit on short lines for a panel that already names the creature: the hit, the stages that changed its
  /// power when any did, and what it did.
  pub fn describe_lines(&self) -> Vec<String> {
    let steps: String = self.taken.harm.describe_steps();
    let mut lines: Vec<String> = vec![format!("tick {}, {}", self.tick, self.taken.describe_hit())];

    if !steps.is_empty() {
      lines.push(format!(" {steps}"));
    }

    lines.push(format!("  {}", self.taken.describe_outcome()));

    lines
  }
}
