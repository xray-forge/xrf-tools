//! The sync test stepper finds each kind of fault its shadows are for.

use std::cell::Cell;
use std::sync::Arc;

use xrf_game_contract::MovementAction;
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_script::{GameAction, GameActionCommand, GameObjectApi, ScriptEvent, ScriptEventKind, SetHealthAction};

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state, attack};
use crate::fixtures::fixture_states::{player_id, press, state, walking_state, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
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

/// A save keeps that a callback was set, but not the function.
#[test]
#[should_panic(expected = "the Reloaded game parts from the test's")]
fn finds_what_a_save_leaves_out() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));

    let mut api: GameObjectApi<'_> = game.open_scripts(0);

    api.set_callback(
      player_id(),
      ScriptEventKind::Hit,
      Some(Arc::new(
        |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
          SetHealthAction { health: 1.0 }.run(api, object).expect("a creature");
        },
      )),
    );
    api.close();

    (game, stalker)
  });

  attack(&mut stepper, stalker);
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
