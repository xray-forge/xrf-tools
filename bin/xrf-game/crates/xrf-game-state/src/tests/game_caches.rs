//! What play reads as it asks is read again from fresh caches, a loaded creature's health visual among it, as the test
//! stepper's reloaded game steps from. A game moving to another level reads its visuals through that level's and keeps
//! how far its sounds carry.

use std::sync::Arc;

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectVisual};
use xrf_game_sound::SoundRangeCache;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;
use xrf_visual::AnimatedSkeleton;

use crate::fixtures::combat_fixtures::{ATTACK_TICKS, SHOT, add_shooter_at, arm, armed_state};
use crate::fixtures::fixture_states::{LEVEL, NEXT_LEVEL, STALKERS, next_level, record, static_data_mut, travel_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_visuals::GameLevelVisuals;

/// The visual the target wears, the fixtures' skeleton carrying [`VEST_USER_DATA`].
const VEST_VISUAL: &str = "actors\\stalker_vest\\stalker_vest_1";

/// User data naming light immunities, which take a quarter of a bullet where the stalker section takes it whole.
const VEST_USER_DATA: &str = "[immunities]\nimmunities_sect = light_immunities\n";

/// `system.ltx` of the configs the visual's user data resolves in.
const SYSTEM: &str = "\
[light_immunities]
burn_immunity = 1
shock_immunity = 1
chemical_burn_immunity = 1
radiation_immunity = 1
telepatic_immunity = 1
wound_immunity = 1
fire_wound_immunity = 0.25
strike_immunity = 1
explosion_immunity = 1
";

/// The armed game over configs holding [`SYSTEM`], with a stalker wearing [`VEST_VISUAL`] standing 10 m
/// aside of the player as the player stands, and a shooter standing to shoot it; answers the game, the target and the
/// shooter.
fn vest_game() -> (GameState, (ObjectId, ObjectId)) {
  let mut game: GameState = armed_state();
  let mut skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();
  let Ok(vest) = Arc::try_unwrap(FixtureSkeletons::skeleton()) else {
    panic!("a skeleton of its own");
  };
  let vest: AnimatedSkeleton = vest.with_user_data(Some(String::from(VEST_USER_DATA)));

  skeletons.skeletons.insert(String::from(VEST_VISUAL), Arc::new(vest));
  static_data_mut(&mut game).configs = Some(Arc::new(TextConfigSource::new(SYSTEM, &[])));
  game.caches.enter_level(GameLevelVisuals {
    skeletons: Arc::new(skeletons),
    shells: Arc::new(FixtureShells::of_fixture()),
  });

  let target: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(
          String::from("vest"),
          ClsId::AiStlS,
          Vec3::new(10.0, 0.0, 0.0),
          STALKERS + 2,
        )
      },
      Some(LEVEL),
    )
    .expect("a free id");

  game.world.objects.set_creature(target, ObjectCreature { health: 1.0 });
  game
    .world
    .objects
    .set_visual(target, ObjectVisual::of_name(VEST_VISUAL).expect("a visual"));
  game.world.objects.bring_online(target, 0);

  let shooter: ObjectId = add_shooter_at(&mut game, 10.0);

  arm(&mut game, (shooter, 30));

  (game, (target, shooter))
}

#[test]
fn a_hit_is_weighed_by_the_immunity_the_visual_worn_names() {
  let (mut stepper, (target, shooter)): (SyncTestStepper, (ObjectId, ObjectId)) = SyncTestStepper::new_with(vest_game);
  let lost: Vec<f32> = stepper
    .run(
      [GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
        attacker: shooter.get_raw(),
        target: Some(target.get_raw()),
      }))],
      ATTACK_TICKS,
    )
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == target => Some(damage.lost),
      _ => None,
    })
    .collect();

  assert!(!lost.is_empty(), "the shooter hits the target");
  // A quarter of the near 0.6 a hit takes by the stalker section's immunity, less the bullet's fall over its flight.
  assert!(lost.iter().all(|lost| (0.14..0.16).contains(lost)), "{lost:?}");
}

#[test]
fn a_game_moving_to_another_level_reads_the_visuals_only_that_level_holds() {
  let mut game: GameState = travel_state();
  let sounds: Arc<FixtureSoundRanges> = Arc::new(FixtureSoundRanges::new([(SHOT, 60.0)]));

  game
    .caches
    .set_sound_ranges(SoundRangeCache::new(Arc::clone(&sounds) as _));
  assert_eq!(game.caches.sound_ranges_mut().find_or_read(SHOT), Ok(60.0));

  game.caches.enter_level(GameLevelVisuals {
    skeletons: Arc::new(FixtureSkeletons::default()),
    shells: Arc::new(FixtureShells::default()),
  });

  assert!(
    game.caches.shells_mut().find_or_read(FixtureShells::CRATE).is_err(),
    "the first level holds no crate"
  );
  assert!(
    game
      .caches
      .body_models_mut()
      .find_or_read(FixtureSkeletons::VISUAL)
      .is_err(),
    "the first level holds no stalker"
  );
  // The next level's visuals hold both.
  assert_eq!(
    game.apply(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
      next_level(Some(NEXT_LEVEL), None)
    )))),
    LoopOutcome::Taken
  );
  assert!(
    game.caches.shells_mut().find_or_read(FixtureShells::CRATE).is_ok(),
    "the crate's shell is read again through the level entered"
  );
  assert!(
    game
      .caches
      .body_models_mut()
      .find_or_read(FixtureSkeletons::VISUAL)
      .is_ok(),
    "the stalker's body model is read again through the level entered"
  );
  assert_eq!(game.caches.sound_ranges_mut().find_or_read(SHOT), Ok(60.0));
  assert_eq!(sounds.count_reads(), 1, "a sound reads alike on every level");
}
