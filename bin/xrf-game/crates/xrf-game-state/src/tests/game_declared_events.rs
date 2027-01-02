//! Events that definitions declare, as scripts emit and hear them beside the rules.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::{MovementAction, MovementInputKind};
use xrf_game_expression::{ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields};
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_movement::MovementInput;
use xrf_game_objects::ObjectId;
use xrf_game_script::{EmittedEvent, EventError, GameObjectApi, ScriptEvent, ScriptModule, ScriptValue};

use crate::fixtures::combat_fixtures::add_shooter;
use crate::fixtures::definition_fixtures::read_script_definitions;
use crate::fixtures::fixture_states::{player_control, player_id, set_fact, state, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_control::GameControl;
use crate::state::game_state::GameState;

const EVENTS: &str = "\
[fact.warned]

[event.camp.ambush]
fields = { subject = object, strength = number, place = text, loud = boolean, finder = ?object }

[event.camp.alarm]

[rule.warn]
on = camp.ambush
if = event.strength > 0.5 and event.loud and event.finder == none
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
    ("subject", ExpressionFieldValue::Object(subject)),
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

      Ok(api.emit_event("camp.alarm", &ExpressionFields::default(), Duration::ZERO)?)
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

    api
      .emit_event("camp.ambush", &ambush(player_id()), Duration::ZERO)
      .expect("emitted");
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
      fields([("leader", ExpressionFieldValue::Object(player_id()))]),
      "has no field 'leader'",
    ),
    (
      "camp.ambush",
      fields([("subject", ExpressionFieldValue::Number(1.0))]),
      "takes a value of type 'object', not 'number'",
    ),
    (
      "camp.ambush",
      fields([("subject", ExpressionFieldValue::Object(player_id()))]),
      "needs its field 'loud', which is left out",
    ),
    (
      "camp.ambush",
      ambush(gone),
      "needs its field 'subject', and no object is given that is there",
    ),
    (
      "camp.alarm",
      ExpressionFields::default(),
      "no rule, state machine or script handler waits for 'camp.alarm'",
    ),
  ] {
    let error: EventError = api
      .emit_event(event, &given, Duration::ZERO)
      .expect_err("an event to refuse");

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
        value: ExpressionFieldValue::Object(leaver),
      }])
      .collect();

    api
      .emit_event("camp.ambush", &ambush(leaver), Duration::ZERO)
      .expect("emitted");
    api.emit_event("camp.ambush", &finder, Duration::ZERO).expect("emitted");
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
          api.emit_event("camp.alarm", &ExpressionFields::default(), Duration::ZERO)?;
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

/// Returns a module whose handlers write the tick and the subject of each ambush and alarm told.
fn telling() -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::new("camp");

  for event in ["camp.ambush", "camp.alarm"] {
    module.add_handler(
      event,
      Arc::new(move |api: &mut GameObjectApi<'_>, told: &ScriptEvent| {
        let subject: String = told
          .get_subject()
          .map(|subject| format!(" {subject}"))
          .unwrap_or_default();
        let text: String = format!("{event}{subject} {}", api.get_tick());

        tell(api, "told", text);

        Ok(())
      }),
    );
  }

  module
}

/// The stepper saves and loads every tick, so each waits through saves.
#[test]
fn a_delayed_event_is_told_once_its_time_of_play_has_passed() {
  let module: ScriptModule = telling();
  let (mut stepper, leaver): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game_with(&module);
    let leaver: ObjectId = add_shooter(&mut game);

    (game, leaver)
  });

  // Before the first step, when the game does not know yet how long a tick is.
  stepper.edit(|game, tick| {
    let mut api: GameObjectApi<'_> = game.open_scripts(tick);

    for (subject, milliseconds) in [(player_id(), 50), (leaver, 40), (player_id(), 20)] {
      api
        .emit_event("camp.ambush", &ambush(subject), Duration::from_millis(milliseconds))
        .expect("emitted");
    }

    api
      .emit_event("camp.alarm", &ExpressionFields::default(), Duration::from_millis(20))
      .expect("emitted");
    api.close();
  });
  stepper.run([], 2);
  assert_eq!(stepper.get_state().progress.emitted_events.len(), 4, "none is due yet");
  stepper.edit(|game, _| assert!(game.release(leaver)));
  stepper.run([], 5);

  let player: ObjectId = player_id();

  assert_eq!(
    told(stepper.get_state(), "told"),
    Some(format!("camp.ambush {player} 2, camp.alarm 2, camp.ambush {player} 5"))
  );
  assert!(stepper.get_state().progress.emitted_events.is_empty());
}

#[test]
fn cancels_the_waiting_events_of_one_name_and_subject() {
  let mut game: GameState = game_with(&telling());
  let other: ObjectId = add_shooter(&mut game);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let alarm: ExpressionFields = ExpressionFields::default();

  for subject in [player_id(), other, player_id()] {
    api
      .emit_event("camp.ambush", &ambush(subject), Duration::from_secs(30))
      .expect("emitted");
  }

  api.emit_event("camp.alarm", &alarm, Duration::ZERO).expect("emitted");

  assert_eq!(api.cancel_event("camp.ambush", Some(player_id())), Ok(2));
  assert_eq!(api.cancel_event("camp.ambush", Some(player_id())), Ok(0));
  assert_eq!(api.cancel_event("camp.alarm", None), Ok(1));

  for (event, subject, reason) in [
    ("camp.ambush", None, "needs its field 'subject'"),
    ("camp.alarm", Some(other), "has no field 'subject'"),
    ("camp.alar", None, "did you mean 'camp.alarm'?"),
  ] {
    let error: EventError = api.cancel_event(event, subject).expect_err("a refusal");

    assert!(error.to_string().contains(reason), "{error}");
  }

  api.close();
  assert_eq!(game.progress.emitted_events.len(), 1);
  assert_eq!(game.progress.emitted_events[0].fields.get_subject(), Some(other));
}

/// The timer starts as somebody dies, and the fact stops it.
#[test]
fn rules_start_a_timer_by_a_delay_and_stop_it_by_cancelling() {
  const RULES: &str = "\
[fact.armed]
[fact.stopped]
[fact.exploded]
type = integer

[event.bomb.timer]
fields = { subject = object }

[rule.arm]
if = fact.armed
do = emit_event(bomb.timer, subject = actor, delay = 0.05)

[rule.stop]
if = fact.stopped
do = cancel_event(bomb.timer, subject = actor)

[rule.explode]
on = bomb.timer
do = increment_fact(exploded)
";

  for (is_stopped, exploded) in [(false, 1), (true, 0)] {
    let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
      let GameDefinitions {
        facts, events, rules, ..
      } = read_script_definitions(RULES);
      let mut game: GameState = state();
      let data = static_data_mut(&mut game);

      data.facts = facts;
      data.events = events;
      data.world_rules = rules;

      game
    });

    stepper.step([set_fact("armed", Some("true"))]);
    stepper.run([], 2);

    if is_stopped {
      stepper.step([set_fact("stopped", Some("true"))]);
    }

    stepper.run([], 6);

    let game: &GameState = stepper.get_state();
    let facts: FactValues<'_> = FactValues::new(&game.static_data.facts, &game.progress.facts);

    assert_eq!(
      facts.get(game.static_data.facts.find("exploded").expect("a fact")),
      Some(&FactValue::Integer(exploded)),
      "stopped: {is_stopped}"
    );
  }
}

#[test]
fn cancels_the_events_of_a_subject_that_has_left() {
  let mut game: GameState = game_with(&telling());
  let leaver: ObjectId = add_shooter(&mut game);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  api
    .emit_event("camp.ambush", &ambush(leaver), Duration::from_secs(30))
    .expect("emitted");
  api.close();
  assert!(game.release(leaver));
  assert_eq!(game.open_scripts(0).cancel_event("camp.ambush", Some(leaver)), Ok(1));
}

#[test]
fn events_that_wait_by_a_delay_count_towards_the_limit() {
  let mut game: GameState = game_with(&telling());
  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let alarm: ExpressionFields = ExpressionFields::default();

  for _ in 0..EmittedEvent::MAX_WAITING {
    api
      .emit_event("camp.alarm", &alarm, Duration::from_secs(30))
      .expect("emitted");
  }

  assert_eq!(
    api.emit_event("camp.alarm", &alarm, Duration::ZERO),
    Err(EventError::TooMany)
  );
}
