//! A hit that is asked for lands at the next tick like any other, once for each ask.

use xrf_game_contract::Hit;
use xrf_game_health::{CreatureDamage, CreatureHarm};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::fixtures::fixture_states::{player_id, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_hit_command::GameHitCommand;
use crate::state::game_hit_error::GameHitError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

fn hit_of(creature: ObjectId) -> GameHitCommand {
  GameHitCommand {
    creature: creature.get_raw(),
    damage_type: String::from("bullet"),
    power: 0.3,
    armor_piercing: 0.0,
    bone: None,
    attacker: None,
  }
}

fn command(hit: GameHitCommand) -> GameCommand {
  world_command(GameWorldCommand::Hit(hit))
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
  let dealt: GameHitCommand = GameHitCommand {
    bone: Some(String::from("SPINE")),
    attacker: Some(shooter.get_raw()),
    ..hit_of(player_id())
  };
  let damage: Vec<CreatureDamage> = list_damage(&stepper.run([command(dealt), command(hit_of(shooter))], 3));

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
  let hit: GameHitCommand = hit_of(shooter);
  let creature: u64 = shooter.get_raw();

  stepper.run([], 1);

  let on_bone: GameHitCommand = GameHitCommand {
    bone: Some(String::from("tail")),
    ..hit.clone()
  };

  assert_eq!(
    stepper.step_refused(command(on_bone.clone())),
    GameError::Hit(GameHitError::NoBody { creature }),
    "it has no visual"
  );

  for (refused, error) in [
    (
      GameHitCommand {
        creature: 999,
        ..hit.clone()
      },
      GameHitError::NoCreature { creature: 999 },
    ),
    (
      GameHitCommand {
        attacker: Some(999),
        ..hit.clone()
      },
      GameHitError::NoAttacker { attacker: 999 },
    ),
    (
      GameHitCommand {
        damage_type: String::from("laser"),
        ..hit.clone()
      },
      GameHitError::NoDamageType {
        damage_type: String::from("laser"),
      },
    ),
    (
      GameHitCommand {
        creature: player_id().get_raw(),
        ..on_bone
      },
      GameHitError::NoBone {
        creature: player_id().get_raw(),
        bone: String::from("tail"),
      },
    ),
    (
      GameHitCommand {
        power: 0.0,
        ..hit.clone()
      },
      GameHitError::BadStrength {
        power: 0.0,
        armor_piercing: 0.0,
      },
    ),
    (
      GameHitCommand {
        armor_piercing: -1.0,
        ..hit.clone()
      },
      GameHitError::BadStrength {
        power: 0.3,
        armor_piercing: -1.0,
      },
    ),
  ] {
    assert_eq!(stepper.step_refused(command(refused)), GameError::Hit(error));
  }

  stepper.run(
    [command(GameHitCommand {
      power: 9.0,
      ..hit.clone()
    })],
    1,
  );

  assert_eq!(
    stepper.step_refused(command(hit)),
    GameError::Hit(GameHitError::NoCreature { creature }),
    "the dead take none"
  );
}
