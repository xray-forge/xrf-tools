use serde_json::{Value, json};
use xrf_game_attributes::{AttributeAggregate, AttributeId, CreatureAttributes};
use xrf_game_effects::{ActiveEffect, ActiveEffects, EffectEnd, EffectId, EffectSource};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, ObjectCreature};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, state};

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::tests::fixtures::affected;

fn read(stepper: &LoopStepper<GameState>) -> GameInspectObject {
  GameInspectRead {
    target: GameObjectReference::Id(player_id()),
  }
  .read(stepper)
  .object
  .expect("the player stands")
}

#[test]
fn tells_each_effect_with_its_cause_and_time_left_and_what_changes_each_attribute() {
  let object: GameInspectObject = read(&affected());

  assert_eq!(
    object.describe_effects(),
    [
      "load, 2.0 s left",
      "  by command, tick 0",
      "  carry_weight +0.5",
      "hunger, until removed",
      "  by command, tick 0",
      "  satiety ×0.5",
    ]
  );
  assert_eq!(
    object.describe_attributes(),
    [
      "satiety 0.400: base 0.800, ×0.5",
      "radiation 0.000",
      "alcohol 0.000",
      "carry_weight: +0.5",
    ]
  );
}

#[test]
fn tells_the_item_used_the_game_clock_the_stacks_and_sums_without_the_error_of_floats() {
  let mut stepper: LoopStepper<GameState> = affected();

  stepper
    .restore(1, |game| {
      let hunger: EffectId = game.static_data.effects.find("hunger").expect("the effect");
      let mut row: CreatureAttributes = CreatureAttributes::default();

      row.set_aggregates(vec![AttributeAggregate {
        attribute: AttributeId::CARRY_WEIGHT,
        add: 0.3 + 0.4,
        multiply: 0.9 * 0.9,
      }]);
      game.world.stores.attributes.insert(player_id(), row, 1);
      game.world.stores.effects.insert(
        player_id(),
        ActiveEffects {
          effects: vec![ActiveEffect {
            effect: hunger,
            source: EffectSource::Item {
              item: player_id(),
              entity: EntityName::new("vodka"),
            },
            applied: 1,
            end: Some(EffectEnd::Game(game.progress.time.get_elapsed() + 1_500)),
            stacks: 2,
          }],
        },
        1,
      );

      Ok(())
    })
    .expect("the rows");

  let object: GameInspectObject = read(&stepper);

  assert_eq!(
    object.describe_effects(),
    [
      String::from("hunger ×2, 1.5 s of game time left"),
      format!("  by item {} vodka, tick 1", player_id().get_raw()),
      String::from("  satiety ×0.5"),
    ]
  );
  assert_eq!(object.describe_attributes()[3], "carry_weight: +0.7, ×0.81");
}

#[test]
fn reads_neither_effects_nor_attributes_of_an_offline_creature_which_nothing_holds() {
  let mut game: GameState = state();

  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  let object: GameInspectObject = read(&LoopStepper::new(STEP, game));
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(reading.get("effects"), Some(&Value::Null));
  assert_eq!(reading.get("attributes"), Some(&Value::Null));
}

#[test]
fn reads_for_agents_what_acts_on_a_creature_the_base_null_where_a_config_gives_it() {
  let object: GameInspectObject = read(&affected());
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(
    reading["effects"][1],
    json!({
      "effect": "hunger",
      "source": "command",
      "itemId": null,
      "itemEntity": null,
      "appliedTick": 0,
      "clock": null,
      "remainingS": null,
      "stacks": 1,
      "modifiers": [{ "attribute": "satiety", "operation": "multiply", "magnitude": 0.5 }],
    })
  );
  assert_eq!(reading["effects"][0]["clock"], "simulation");
  assert_eq!(
    reading["attributes"][3],
    json!({ "attribute": "carry_weight", "base": null, "value": null, "add": 0.5, "multiply": 1.0 })
  );
}
