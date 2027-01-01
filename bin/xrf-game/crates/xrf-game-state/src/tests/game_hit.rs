//! A hit that is asked for lands at the next tick like any other, once for each ask.

use xrf_game_body::BoneError;
use xrf_game_contract::Hit;
use xrf_game_health::{CreatureDamage, CreatureHarm};
use xrf_game_objects::ObjectId;
use xrf_game_script::{CreatureError, GameActionError};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::fixtures::fixture_states::{player_id, run_action};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// Hits `creature` with a bullet of a power of 0.3, or as `parameters` say instead.
fn hit(creature: ObjectId, parameters: &[(&str, &str)]) -> GameCommand {
  let parameters: Vec<(&str, &str)> = [("damage_type", "bullet"), ("power", "0.3")]
    .into_iter()
    .chain(parameters.iter().copied())
    .collect();

  run_action("hit", Some(creature), &parameters)
}

fn list_damage(events: &[GameEvent]) -> Vec<CreatureDamage> {
  events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) => Some(damage.clone()),
      _ => None,
    })
    .collect()
}

fn open() -> (SyncTestStepper, ObjectId) {
  SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let shooter: ObjectId = add_shooter(&mut game);

    (game, shooter)
  })
}

#[test]
fn a_hit_does_what_its_preview_says_and_counts_as_dealt_by_its_attacker() {
  let (mut stepper, shooter): (SyncTestStepper, ObjectId) = open();

  stepper.run([], 1);

  let preview: CreatureHarm = {
    let game: &GameState = stepper.get_state();

    game
      .preview_hit(&Hit {
        target: player_id(),
        owner: shooter,
        weapon: None,
        bone: Some(String::from("spine")),
        damage_type: game
          .static_data
          .damage_types
          .get_names()
          .find("bullet")
          .expect("a type"),
        power: 0.3,
        armor_piercing: 0.0,
        direction: Vec3::ZERO,
        impulse: 0.0,
      })
      .expect("a harm")
  };
  let attacker: String = shooter.to_string();
  let dealt: GameCommand = hit(player_id(), &[("bone", "SPINE"), ("attacker", &attacker)]);
  let damage: Vec<CreatureDamage> = list_damage(&stepper.run([dealt, hit(shooter, &[])], 3));

  assert_eq!(damage.len(), 2, "each once");
  assert_eq!(damage[0].harm, preview);
  assert_eq!((damage[0].hit.target, damage[0].hit.owner), (player_id(), shooter));
  assert_eq!(damage[0].hit.bone.as_deref(), Some("spine"), "as the body names it");
  assert_eq!(damage[1].hit.owner, shooter, "with no attacker it is its own");
  assert_eq!(damage[1].hit.bone, None);
  assert!(stepper.get_state().world.stores.requests.is_empty());
}

#[test]
fn refuses_a_hit_that_nothing_would_take() {
  let (mut stepper, shooter): (SyncTestStepper, ObjectId) = open();
  let nobody: ObjectId = ObjectId::of_index(999);
  let creature: u64 = shooter.get_raw();
  let player: u64 = player_id().get_raw();

  stepper.run([], 1);

  for (command, error) in [
    (
      hit(shooter, &[("bone", "tail")]),
      GameActionError::Bone(BoneError::NoBody { creature }),
    ),
    (
      hit(player_id(), &[("bone", "tail")]),
      GameActionError::Bone(BoneError::NoBone {
        creature: player,
        bone: String::from("tail"),
      }),
    ),
    (
      hit(nobody, &[]),
      GameActionError::Object(String::from("the game has no object 999")),
    ),
  ] {
    assert_eq!(stepper.step_refused(command), GameError::Action(error));
  }

  for parameter in [
    ("attacker", "999"),
    ("damage_type", "laser"),
    ("power", "0"),
    ("power", "NaN"),
    ("armor_piercing", "-1"),
  ] {
    let refused: GameError = stepper.step_refused(hit(shooter, &[parameter]));

    assert!(
      matches!(refused, GameError::Action(GameActionError::Parameters(_))),
      "{refused:?}"
    );
  }

  stepper.run([hit(shooter, &[("power", "9")])], 1);

  assert_eq!(
    stepper.step_refused(hit(shooter, &[])),
    GameError::Action(GameActionError::Creature(CreatureError::Dead { object: creature })),
    "the dead take none"
  );
}
