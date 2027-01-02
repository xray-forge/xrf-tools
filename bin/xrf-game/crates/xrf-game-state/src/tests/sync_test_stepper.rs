//! The sync test stepper finds each kind of fault its shadows are for.

use std::cell::Cell;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::MovementAction;
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_script::{EventDefinitions, GameActionCommand, GameObjectApi, ScriptModule, ScriptValue};

use crate::fixtures::fixture_states::{player_id, press, state, walking_state, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

#[test]
#[should_panic(expected = "the Repeated game parts from the test's at tick 1, in fields world.objects.creatures")]
fn finds_a_game_that_differs_from_run_to_run() {
  let health: Cell<f32> = Cell::new(1.0);
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = state();

    health.set(health.get() / 2.0);
    game
      .world
      .objects
      .set_creature(player_id(), ObjectCreature { health: health.get() });

    game
  });

  stepper.step([]);
}

/// The count of a tick's draws is left out of a save, as nothing in play draws before the tick.
#[test]
#[should_panic(expected = "the Reloaded game parts from the test's")]
fn finds_what_a_save_leaves_out() {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_binder(
    "drawing",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
      let draw: f64 = api.draw();

      api.set_value(object, "draw", ScriptValue::Number(draw));
    }),
  );

  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = walking_state();

    game.hooks =
      ResolvedHooks::resolve(std::slice::from_ref(&module), &EventDefinitions::default()).expect("the script's hooks");

    let mut api: GameObjectApi<'_> = game.open_scripts(0);

    assert!(api.bind(player_id(), "drawing"));
    api.draw();
    api.close();

    game
  });

  stepper.step([]);
}

#[test]
#[should_panic(expected = "the Reversed game parts from the test's at tick 1")]
fn finds_commands_whose_order_matters() {
  let (mut stepper, ()): (SyncTestStepper, ()) = SyncTestStepper::new_in_any_order(|| (walking_state(), ()));

  stepper.step([
    press(MovementAction::Forward, true),
    press(MovementAction::Forward, false),
  ]);
}

#[test]
#[should_panic(expected = "commands of tick 0 are refused")]
fn finds_a_refused_command() {
  SyncTestStepper::new(state).step([world_command(GameWorldCommand::RunAction(
    GameActionCommand::new("stagger").with_object(9_999),
  ))]);
}
