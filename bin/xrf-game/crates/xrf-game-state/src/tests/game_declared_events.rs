//! Events that definitions declare, as scripts emit and hear them beside the rules.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::{MovementAction, MovementInputKind};
use xrf_game_expression::{ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields};
use xrf_game_movement::MovementInput;
use xrf_game_objects::ObjectId;
use xrf_game_script::{EventError, GameObjectApi, ScriptEvent, ScriptModule, ScriptValue};

use crate::fixtures::combat_fixtures::add_shooter;
use crate::fixtures::definition_fixtures::read_script_definitions;
use crate::fixtures::fixture_states::{player_control, player_id, state, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_control::GameControl;
use crate::state::game_state::GameState;

const EVENTS: &str = "\
[fact.warned]

[event.camp.ambush]
fields = { subject = entity, strength = number, place = text, loud = boolean, finder = ?entity }

[event.camp.alarm]

[rule.warn]
on = camp.ambush
if = strength > 0.5 and loud and finder == none
do = set_fact(warned)
";

/// Returns the fields that hold `values`.
fn fields<const N: usize>(values: [(&str, ExpressionFieldValue); N]) -> ExpressionFields {
  values
    .into_iter()
    .map(|(field, value)| ExpressionFieldEntry {
      field: Arc::from(field),
      value,
    })
    .collect()
}

/// Returns what an ambush on `subject` tells.
fn ambush(subject: ObjectId) -> ExpressionFields {
  fields([
    ("subject", ExpressionFieldValue::Entity(subject)),
    ("strength", ExpressionFieldValue::Number(0.75)),
    ("place", ExpressionFieldValue::Text(Arc::from("bridge"))),
    ("loud", ExpressionFieldValue::Boolean(true)),
  ])
}

/// Returns the test game with [`EVENTS`] and the scripts of `module`.
fn game_with(module: &ScriptModule) -> GameState {
  script(state(), module)
}

/// Returns `game` with [`EVENTS`] and the scripts of `module`.
fn script(mut game: GameState, module: &ScriptModule) -> GameState {
  let GameDefinitions {
    facts, events, rules, ..
  } = read_script_definitions(EVENTS);

  game.hooks = ResolvedHooks::resolve(std::slice::from_ref(module), &events).expect("the script's hooks");

  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.events = events;
  data.world_rules = rules;

  game
}

fn tell(api: &mut GameObjectApi<'_>, name: &str, text: String) {
  let player: ObjectId = api.get_actor();
  let told: String = match api.get_value(player, name) {
    Some(ScriptValue::String(told)) => format!("{told}, {text}"),
    _ => text,
  };

  api.set_value(player, name, ScriptValue::String(told));
}

fn told(game: &GameState, name: &str) -> Option<String> {
  match game.world.stores.scripts.values.get(player_id())?.get(name)? {
    ScriptValue::String(told) => Some(told.clone()),
    other => panic!("{other:?}"),
  }
}

/// Describes what the ambush `event` tells.
fn describe(api: &GameObjectApi<'_>, event: &ScriptEvent) -> String {
  let ScriptEvent::Declared(event) = event else {
    panic!("one of the game's own: {event:?}");
  };
  let values: Vec<String> = event
    .fields
    .iter()
    .map(|entry| format!("{}={}", entry.field, entry.value))
    .collect();

  format!("{} at {}", values.join(" "), api.get_tick())
}

/// The handler of the ambush emits an alarm, which is heard a tick later still. The stepper saves and loads every tick.
#[test]
fn handlers_and_rules_hear_an_event_a_script_emits_on_the_next_tick() {
  let mut module: ScriptModule = ScriptModule::new("camp");

  module.add_handler(
    "camp.ambush",
    Arc::new(|api: &mut GameObjectApi<'_>, event: &ScriptEvent| {
      let text: String = describe(api, event);

      tell(api, "told", text);

      Ok(api.emit_event("camp.alarm", &ExpressionFields::default())?)
    }),
  );
  module.add_object_handler(
    "camp.of_one",
    "camp.ambush",
    Arc::new(|api: &mut GameObjectApi<'_>, _: &ScriptEvent| {
      tell(api, "told", String::from("subscribed"));

      Ok(())
    }),
  );
  module.add_handler(
    "camp.alarm",
    Arc::new(|api: &mut GameObjectApi<'_>, event: &ScriptEvent| {
      assert_eq!(event.get_subject(), None);

      let text: String = format!("at {}", api.get_tick());

      tell(api, "alarmed", text);

      Ok(())
    }),
  );

  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = game_with(&module);
    let mut api: GameObjectApi<'_> = game.open_scripts(0);

    api.subscribe(player_id(), "camp.of_one").expect("an object's handler");
    api.close();

    game
  });

  stepper.edit(|game, tick| {
    let mut api: GameObjectApi<'_> = game.open_scripts(tick);

    api.emit_event("camp.ambush", &ambush(player_id())).expect("emitted");
    api.close();
  });

  let emitted: u64 = stepper.get_state().progress.emitted_events[0].due;

  stepper.run([], 3);

  let game: &GameState = stepper.get_state();

  assert_eq!(
    told(game, "told"),
    Some(format!(
      "subscribed, subject={} loud=true place=bridge strength=0.75 at {emitted}",
      player_id()
    ))
  );
  assert_eq!(told(game, "alarmed"), Some(format!("at {}", emitted + 1)));
  assert_eq!(game.logic_trace.get_stats().fired, 1, "the rule hears it too");
}

#[test]
fn refuses_to_emit_what_the_event_does_not_declare_or_nothing_hears() {
  let mut game: GameState = game_with(&ScriptModule::new("camp"));
  let gone: ObjectId = ObjectId::of_index(9_999);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  for (event, given, reason) in [
    (
      "camp.ambus",
      ambush(player_id()),
      "there is no event 'camp.ambus'; did you mean 'camp.ambush'?",
    ),
    (
      "camp.ambush",
      fields([("leader", ExpressionFieldValue::Entity(player_id()))]),
      "has no field 'leader'",
    ),
    (
      "camp.ambush",
      fields([("subject", ExpressionFieldValue::Number(1.0))]),
      "takes a value of type 'entity', not 'number'",
    ),
    (
      "camp.ambush",
      fields([("subject", ExpressionFieldValue::Entity(player_id()))]),
      "needs its field 'loud', which is left out",
    ),
    (
      "camp.ambush",
      ambush(gone),
      "needs its field 'subject', and no entity is given that is there",
    ),
    (
      "camp.alarm",
      ExpressionFields::default(),
      "no rule, state machine or script handler waits for 'camp.alarm'",
    ),
  ] {
    let error: EventError = api.emit_event(event, &given).expect_err("an event to refuse");

    assert!(error.to_string().contains(reason), "{error}");
  }

  api.close();
  assert!(game.progress.emitted_events.is_empty());
}

#[test]
fn an_event_loses_an_optional_entity_that_left_the_game_and_is_dropped_without_a_needed_one() {
  let mut module: ScriptModule = ScriptModule::new("camp");

  module.add_handler(
    "camp.ambush",
    Arc::new(|api: &mut GameObjectApi<'_>, event: &ScriptEvent| {
      let text: String = describe(api, event);

      tell(api, "told", text);

      Ok(())
    }),
  );

  let (mut stepper, leaver): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game_with(&module);
    let leaver: ObjectId = add_shooter(&mut game);

    (game, leaver)
  });

  stepper.edit(|game, tick| {
    let mut api: GameObjectApi<'_> = game.open_scripts(tick);
    let finder: ExpressionFields = ambush(player_id())
      .iter()
      .cloned()
      .chain([ExpressionFieldEntry {
        field: Arc::from("finder"),
        value: ExpressionFieldValue::Entity(leaver),
      }])
      .collect();

    api.emit_event("camp.ambush", &ambush(leaver)).expect("emitted");
    api.emit_event("camp.ambush", &finder).expect("emitted");
    api.close();
    assert!(game.release(leaver));
  });
  stepper.run([], 3);

  let told: String = told(stepper.get_state(), "told").expect("the second is told");

  assert!(
    told.starts_with(&format!(
      "subject={} loud=true place=bridge strength=0.75 at ",
      player_id()
    )),
    "{told}"
  );
  assert!(!told.contains("finder") && !told.contains(", "), "{told}");
}

/// A jump is told before the emitted events of its tick are.
#[test]
fn an_event_emitted_before_the_logic_of_a_tick_still_waits_for_the_next() {
  let mut module: ScriptModule = ScriptModule::new("camp");

  for event in ["jumped", "camp.alarm"] {
    module.add_handler(
      event,
      Arc::new(move |api: &mut GameObjectApi<'_>, _: &ScriptEvent| {
        let text: String = api.get_tick().to_string();

        tell(api, "told", text);

        if event == "jumped" {
          api.emit_event("camp.alarm", &ExpressionFields::default())?;
        }

        Ok(())
      }),
    );
  }

  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| script(walking_state(), &module));

  stepper.run([], 20);
  stepper.run(
    [player_control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Up,
        is_pressed: true,
      },
    }))],
    3,
  );
  assert_eq!(told(stepper.get_state(), "told"), Some(String::from("20, 21")));
}
