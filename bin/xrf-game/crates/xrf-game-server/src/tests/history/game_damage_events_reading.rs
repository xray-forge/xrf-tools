use serde_json::{Value, json};

use crate::fixtures::fixture_damage_history::damage_history;
use crate::read::events::game_damage_events_reading::GameDamageEventsReading;
use crate::read::events::game_damage_history::GameDamageHistory;
use crate::read::events::game_damage_taken::GameDamageTaken;

#[test]
fn says_each_hit_a_line_the_newest_first_with_the_power_after_every_stage_and_the_harm() {
  assert_eq!(
    GameDamageEventsReading::of(&damage_history(), None, None, 50).describe(),
    [
      "Tick 30: 2 hit by 9: radiation 0.250: adds 0.250 radiation; health 1.000",
      "Tick 20: 1 hit by 2 with 7 on bip01_spine (body, torso): bullet 1.000 piercing 0.500 → vest 12 0.500 → \
       protection (charm 13 protection_bullet +0.25) 0.250 → damage taken 0.125: takes 0.125 health, takes 0.062 \
       stamina, wounds by 0.500; health 0.625",
      "Tick 10: 1 hit by 1: impact 0.250: takes 0.250 health; health 0.750",
    ]
  );
}

#[test]
fn reads_the_hits_on_one_creature_and_counts_the_older_of_it_alone() {
  let history: GameDamageHistory = damage_history();
  let page: Vec<String> = GameDamageEventsReading::of(&history, Some(1), None, 1).describe();

  assert!(page[0].starts_with("Tick 20: 1 hit by 2"), "{page:?}");
  assert_eq!(
    page[1..],
    ["1 older event is kept: ask for more, as damage events <count> [creature]"]
  );
  assert_eq!(
    GameDamageEventsReading::of(&history, Some(9), None, 50).describe(),
    [GameDamageEventsReading::NOTHING_MATCHED],
    "an attacker is not one hit"
  );
  assert_eq!(
    GameDamageEventsReading::of(&GameDamageHistory::default(), None, None, 50).describe(),
    [GameDamageEventsReading::NOTHING_TOLD]
  );
}

#[test]
fn reads_for_agents_the_steps_of_a_hit_with_the_items_that_took_part() {
  let reading: Value =
    serde_json::to_value(GameDamageEventsReading::of(&damage_history(), Some(1), Some(10), 50)).expect("serialized");

  assert_eq!(
    reading["events"],
    json!([{
      "tick": 20,
      "objectId": 1,
      "attackerId": 2,
      "weaponId": 7,
      "damageType": "bullet",
      "bone": "bip01_spine",
      "zones": ["body", "torso"],
      "power": 1.0,
      "armorPiercing": 0.5,
      "steps": [
        { "stage": "worn_armor", "itemId": 12, "itemEntity": "vest", "items": [], "power": 0.5 },
        {
          "stage": "protection",
          "itemId": null,
          "itemEntity": null,
          "items": [{
            "itemId": 13,
            "itemEntity": "charm",
            "attribute": "protection_bullet",
            "operation": "add",
            "magnitude": 0.25,
          }],
          "power": 0.25,
        },
        { "stage": "damage_taken", "itemId": null, "itemEntity": null, "items": [], "power": 0.125 },
      ],
      "powerLeft": 0.125,
      "healthLost": 0.125,
      "staminaLost": 0.0625,
      "added": null,
      "wound": 0.5,
      "targetState": "alive",
      "health": 0.625,
    }])
  );
}

#[test]
fn says_that_a_hit_took_no_health_from_the_spared_and_nothing_from_the_dead() {
  let taken: GameDamageTaken = damage_history().iter_newest().last().expect("the fall").event.clone();
  let describe = |target_state: &'static str| -> String {
    GameDamageTaken {
      target_state,
      ..taken.clone()
    }
    .describe()
  };

  assert_eq!(
    describe(GameDamageTaken::SPARED),
    "1 hit by 1: impact 0.250: takes 0.250 health; spared the loss of health, health 0.750"
  );
  assert_eq!(
    describe(GameDamageTaken::DEAD),
    "1 hit by 1: impact 0.250: already dead"
  );
}
