use serde_json::json;

use crate::fixtures::fixture_effect_history::effect_history;
use crate::read::events::game_effect_events_reading::GameEffectEventsReading;
use crate::read::events::game_effect_history::GameEffectHistory;

#[test]
fn says_each_change_a_line_the_newest_first_with_its_creature_and_cause() {
  let history: GameEffectHistory = effect_history();

  assert_eq!(
    GameEffectEventsReading::of(&history, None, None, 50).describe(),
    [
      "Tick 210: 1 expired load, by item 12 vodka",
      "Tick 30: 2 removed hunger, by command",
      "Tick 20: 2 applied hunger, by command",
      "Tick 10: 1 applied load, by item 12 vodka",
    ]
  );
}

#[test]
fn reads_the_changes_of_one_creature_and_counts_the_older_of_it_alone() {
  let history: GameEffectHistory = effect_history();

  assert_eq!(
    GameEffectEventsReading::of(&history, Some(1), None, 1).describe(),
    [
      "Tick 210: 1 expired load, by item 12 vodka",
      "1 older event is kept: ask for more, as effects events <count> [creature]",
    ]
  );
  assert_eq!(
    GameEffectEventsReading::of(&history, Some(9), None, 50).describe(),
    [GameEffectEventsReading::NOTHING_MATCHED]
  );
  assert_eq!(
    GameEffectEventsReading::of(&GameEffectHistory::default(), None, None, 50).describe(),
    [GameEffectEventsReading::NOTHING_TOLD]
  );
}

#[test]
fn reads_for_agents_the_changes_after_a_tick() {
  let reading: GameEffectEventsReading = GameEffectEventsReading::of(&effect_history(), None, Some(30), 50);

  assert_eq!(
    serde_json::to_value(&reading).expect("serialized"),
    json!({
      "events": [{
        "tick": 210,
        "objectId": 1,
        "kind": "expired",
        "effect": "load",
        "source": "item",
        "itemId": 12,
        "itemEntity": "vodka",
      }],
      "dropped": 0,
      "oldestTick": 10,
      "newestTick": 210,
      "restores": 0,
      "moreMatched": 0,
    })
  );
}
