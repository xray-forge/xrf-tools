use crate::read::events::game_effect_event_reading::GameEffectEventReading;
use crate::read::events::game_effect_history::GameEffectHistory;
use crate::read::events::game_events_reading::GameEventsReading;

/// Page of the newest changes of effects, returned by the bridge `effect_events` read and shown by `effects events`.
pub type GameEffectEventsReading = GameEventsReading<GameEffectEventReading>;

impl GameEffectEventsReading {
  /// Console answer for an empty history.
  pub(crate) const NOTHING_TOLD: &'static str = "No effect changed since the game began or was loaded";

  /// Console answer when no kept change is of the creature asked for.
  pub(crate) const NOTHING_MATCHED: &'static str = "No effect of that creature changed, of the changes kept";

  /// Creates a page of the newest `rows` changes of `history` after `after_tick`, or of all when `None`, on the
  /// creature with raw id `creature`, or on every one when `None`.
  pub fn of(history: &GameEffectHistory, creature: Option<u64>, after_tick: Option<u64>, rows: usize) -> Self {
    Self::page(
      history,
      after_tick,
      rows,
      |change| creature.is_none_or(|creature| change.object_id.get_raw() == creature),
      GameEffectEventReading::of,
    )
  }

  /// Describes the page as console lines: one per change, then the counts of further and dropped changes.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.newest_tick.is_none() {
      return vec![String::from(Self::NOTHING_TOLD)];
    }

    if self.events.is_empty() && self.more_matched == 0 {
      return vec![String::from(Self::NOTHING_MATCHED)];
    }

    self.describe_page(
      GameEffectEventReading::describe,
      "effects events <count> [creature]",
      GameEffectHistory::CAPACITY,
    )
  }
}
