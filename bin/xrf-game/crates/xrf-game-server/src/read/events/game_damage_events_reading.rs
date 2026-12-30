use crate::read::events::game_damage_event_reading::GameDamageEventReading;
use crate::read::events::game_damage_history::GameDamageHistory;
use crate::read::events::game_events_reading::GameEventsReading;

/// Page of the newest hits taken, returned by the bridge `damage_events` read and shown by `damage events`.
pub type GameDamageEventsReading = GameEventsReading<GameDamageEventReading>;

impl GameDamageEventsReading {
  /// Console answer for an empty history.
  pub(crate) const NOTHING_TOLD: &'static str = "No creature was hit since the game began or was loaded";

  /// Console answer when no kept hit is on the creature asked for.
  pub(crate) const NOTHING_MATCHED: &'static str = "That creature was not hit, of the hits kept";

  /// Creates a page of the newest `rows` hits of `history` after `after_tick`, or of all when `None`, on the creature
  /// with raw id `creature`, or on every one when `None`.
  pub fn of(history: &GameDamageHistory, creature: Option<u64>, after_tick: Option<u64>, rows: usize) -> Self {
    Self::page(
      history,
      after_tick,
      rows,
      |taken| creature.is_none_or(|creature| taken.object_id == creature),
      GameDamageEventReading::of,
    )
  }

  /// Describes the page as console lines: one per hit, then the counts of further and dropped hits.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.newest_tick.is_none() {
      return vec![String::from(Self::NOTHING_TOLD)];
    }

    if self.events.is_empty() && self.more_matched == 0 {
      return vec![String::from(Self::NOTHING_MATCHED)];
    }

    self.describe_page(
      GameDamageEventReading::describe,
      "damage events <count> [creature]",
      GameDamageHistory::CAPACITY,
    )
  }
}
