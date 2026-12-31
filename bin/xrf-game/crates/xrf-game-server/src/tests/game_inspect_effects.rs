use std::sync::Arc;

use serde_json::{Value, json};
use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifierDefinition, AttributeName, CreatureAttributes, ModifierOperation,
};
use xrf_game_contract::ItemType;
use xrf_game_effects::{ActiveEffect, ActiveEffects, EffectEnd, EffectId, EffectSource};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemGear};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, ObjectCreature};
use xrf_game_state::fixtures::combat_fixtures::{STALKER_DEFINITIONS, armed_state, set_health};
use xrf_game_state::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use xrf_game_state::fixtures::fixture_states::{STEP, create_item, edit_inventory, player_id, state, static_data_mut};
use xrf_game_state::{GameDefinitions, GameState};

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::tests::fixtures::{affected, define_effects};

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
      "  by action, tick 0",
      "  carry_weight +0.5",
      "hunger, until removed",
      "  by action, tick 0",
      "  satiety ×0.5",
    ]
  );
  assert_eq!(
    object.describe_attributes(),
    [
      "satiety 0.400: base 0.800, ×0.5",
      "radiation 0.000",
      "alcohol 0.000",
      "carry_weight 35.500: base 35.000, +0.5",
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
  assert_eq!(
    object.describe_attributes()[3],
    "carry_weight 28.917: base 35.000, +0.7, ×0.81"
  );
}

#[test]
fn tells_the_protection_from_a_derived_type_with_the_modifiers_of_both_types() {
  let definitions: GameDefinitions = read_definitions(&format!(
    "{DAMAGE_TYPES}{STALKER_DEFINITIONS}[damage_type.frost]\norder = 11\nderives_from = burn\narmor = flat\n\
     push.rule = none\n"
  ));
  let mut game: GameState = armed_state();

  set_health(static_data_mut(&mut game), &definitions);

  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_aggregates(vec![AttributeAggregate {
    attribute: definitions.attributes.find("protection_burn").expect("declared"),
    add: 0.25,
    multiply: 1.0,
  }]);
  game.world.stores.attributes.insert(player_id(), row, 0);

  let lines: Vec<String> = read(&LoopStepper::new(STEP, game)).describe_attributes();

  for expected in [
    "protection_burn 0.250: base 0.000, +0.25",
    "protection_frost 0.250: base 0.000, +0.25",
  ] {
    assert!(lines.iter().any(|line| line == expected), "{expected}: {lines:?}");
  }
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
fn reads_for_agents_what_acts_on_a_creature_with_the_base_a_config_gives() {
  let object: GameInspectObject = read(&affected());
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(
    reading["effects"][1],
    json!({
      "effect": "hunger",
      "source": "action",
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
    json!({ "attribute": "carry_weight", "base": 35.0, "value": 35.5, "add": 0.5, "multiply": 1.0 })
  );
}

#[test]
fn tells_what_the_player_wears_and_changes_its_attributes_by_it() {
  const OUTFIT: &str = "stalker_outfit";

  let mut game: GameState = state();
  let outfit: ItemDefinition = ItemDefinition {
    gear: ItemGear {
      modifiers: vec![AttributeModifierDefinition {
        attribute: AttributeName::new("carry_weight"),
        operation: ModifierOperation::Add,
        magnitude: 10.0,
      }],
      ..ItemGear::default()
    },
    ..create_item(ItemType::Outfit, "outfit")
  };
  let items: ItemDefinitions = ItemDefinitions::new([(EntityName::new(OUTFIT), outfit)], &game.static_data.attributes);

  static_data_mut(&mut game).items = Arc::new(items);
  define_effects(&mut game);
  assert_eq!(game.get_load(player_id()).max_carry, 35.0);

  let (mut inventory, objects) = edit_inventory(&mut game);

  inventory
    .give(objects, player_id(), &EntityName::new(OUTFIT))
    .expect("given");

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  stepper.step([]).expect("a step");
  assert_eq!(stepper.get_state().get_load(player_id()).max_carry, 45.0);

  let object: GameInspectObject = read(&stepper);
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(object.describe_worn()[1..], ["  carry_weight +10"]);
  assert_eq!(object.describe_attributes()[3], "carry_weight 45.000: base 35.000, +10");
  assert_eq!(reading["worn"][0]["item"]["isOnline"], true);
  assert_eq!(reading["worn"][0]["slot"], "outfit");
  assert_eq!(reading["worn"][0]["share"], 1.0);
}
