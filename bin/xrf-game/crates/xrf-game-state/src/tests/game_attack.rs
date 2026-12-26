//! Holds that an attack ends whole: whatever ends it, its order goes and the trigger it held is let go, so an automatic
//! rifle fires no shot after but the one its pull owes.

use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_weapons::WeaponHand;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state};
use crate::fixtures::fixture_states::player_id;
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Ticks a trigger left held would empty a good part of the magazine in, at a shot every ten.
const LEFT_HELD: u64 = 200;

/// Tells `attacker` to attack the player, or to stop.
fn attack(attacker: ObjectId, is_attacking: bool) -> GameCommand {
  GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
    attacker: attacker.get_raw(),
    target: is_attacking.then(|| player_id().get_raw()),
  }))
}

fn count_shots(events: &[GameEvent]) -> usize {
  events
    .iter()
    .filter(|event| matches!(event, GameEvent::Shot(_)))
    .count()
}

/// Kills creature `id` between ticks, as no shot of the attack does.
fn kill(stepper: &mut SyncTestStepper, id: ObjectId) {
  stepper.edit(|state, _| {
    state.world.objects.set_creature(id, ObjectCreature { health: 0.0 });
  });
}

/// An armed stalker told to attack the player, stopped after the tick it pulls its trigger in, before the one it would
/// let it go in.
fn pull() -> (SyncTestStepper, ObjectId) {
  let (mut stepper, attacker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let attacker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (attacker, 30));

    (game, attacker)
  });
  let is_held = |stepper: &SyncTestStepper| {
    let hand: Option<&WeaponHand> = stepper
      .get_state()
      .world
      .stores
      .weapons
      .holders
      .get(attacker)
      .and_then(|holder| holder.hand.as_ref());

    hand.is_some_and(|hand| hand.is_working)
  };

  stepper.run([attack(attacker, true)], 1);

  for _ in 0..LEFT_HELD {
    if is_held(&stepper) {
      break;
    }

    stepper.run([], 1);
  }

  assert!(is_held(&stepper), "it pulled its trigger");

  (stepper, attacker)
}

/// Runs `stepper` on after `commands` and checks that `attacker`'s attack is over: no order, and no shot but the one
/// its pull owes.
fn expect_over(mut stepper: SyncTestStepper, attacker: ObjectId, commands: Vec<GameCommand>) {
  let events: Vec<GameEvent> = stepper.run(commands, LEFT_HELD);

  assert!(count_shots(&events) <= 1, "its trigger is let go");
  assert!(!stepper.get_state().world.stores.attacks.contains(attacker));
}

#[test]
fn an_attack_ends_as_its_target_dies() {
  let (mut stepper, attacker): (SyncTestStepper, ObjectId) = pull();

  kill(&mut stepper, player_id());
  expect_over(stepper, attacker, Vec::new());
}

#[test]
fn an_attack_ends_as_its_attacker_dies() {
  let (mut stepper, attacker): (SyncTestStepper, ObjectId) = pull();

  kill(&mut stepper, attacker);
  expect_over(stepper, attacker, Vec::new());
}

#[test]
fn an_attack_taken_back_lets_the_trigger_go() {
  let (stepper, attacker): (SyncTestStepper, ObjectId) = pull();

  expect_over(stepper, attacker, vec![attack(attacker, false)]);
}
