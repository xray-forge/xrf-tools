use serde_json::{Value, json};
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{STEP, state};

use crate::read::effects::game_effects_read::GameEffectsRead;
use crate::read::effects::game_effects_report::GameEffectsReport;
use crate::read::game_read::GameRead;
use crate::tests::fixtures::affected;

#[test]
fn counts_the_effects_and_the_creatures_under_each() {
  let report: GameEffectsReport = GameEffectsRead.read(&affected());

  assert_eq!(
    report.describe(),
    ["Effects: 2, creatures: 1", "  hunger on 1", "  load on 1"]
  );
  assert_eq!(
    serde_json::to_value(&report).expect("serialized"),
    json!({
      "effects": 2,
      "creatures": 1,
      "byEffect": [{ "effect": "hunger", "creatures": 1 }, { "effect": "load", "creatures": 1 }],
    })
  );
}

#[test]
fn counts_nothing_where_no_creature_has_an_effect() {
  let stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state());
  let report: GameEffectsReport = GameEffectsRead.read(&stepper);
  let reading: Value = serde_json::to_value(&report).expect("serialized");

  assert_eq!(report.describe(), ["Effects: 0, creatures: 0"]);
  assert_eq!(reading["byEffect"], json!([]));
}
