//! Creatures remember hits and sounds until they die or go offline, and a save keeps the memories.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_behaviour::{CreatureMemory, Sense, Stimulus};
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_contract::{Hit, SoundKind, WeaponCommand};
use xrf_game_graph::GraphVertexId;
use xrf_game_health::CreatureDamage;
use xrf_game_loop::LoopState;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_game_script::{
  EventDefinitions, GameAction, GameObjectApi, GameReadApi, HandlerAnswer, ScriptModule, SetHealthAction,
};
use xrf_game_sound::SoundRangeCache;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{SHOT, add_shooter, add_shooter_at, arm, armed_state};
use crate::fixtures::fixture_states::{LEVEL, player_control, player_id};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// The stalker's spine is in the player's line of fire along `+z`.
fn facing_stalker(module: &ScriptModule) -> (SyncTestStepper, ObjectId) {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (player_id(), 30));
    game.hooks =
      ResolvedHooks::resolve(std::slice::from_ref(module), &EventDefinitions::default()).expect("the script's hooks");
    game.world.objects.set_visual(
      stalker,
      ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
    );
    // The spine box is a metre up, so the eye at the origin looks through its middle.
    game.world.objects.teleport_to(
      stalker,
      ObjectPlace {
        position: Vec3::new(0.0, -1.0, 5.0),
        direction: Vec3::ZERO,
        level: Some(*LEVEL),
        game_vertex: Some(GraphVertexId::of_index(0)),
      },
      TeleportCause::Pose,
    );

    (game, stalker)
  });

  stepper.run([], 60);

  (stepper, stalker)
}

/// Metres at which creatures hear the rifle.
const SHOT_RANGE: f32 = 60.0;

/// One stalker is 30 m to the side and another 80 m. With `is_warm`, the shot's range is read beforehand.
fn hear_shot(is_warm: bool) -> (SyncTestStepper, ObjectId, ObjectId) {
  let (mut stepper, (near, far)): (SyncTestStepper, (ObjectId, ObjectId)) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let near: ObjectId = add_shooter_at(&mut game, 30.0);
    let far: ObjectId = add_shooter_at(&mut game, 80.0);
    let mut ranges: SoundRangeCache = SoundRangeCache::new(Arc::new(FixtureSoundRanges::new([(SHOT, SHOT_RANGE)])));

    if is_warm {
      create_test_pool(1).install(|| ranges.prefetch([SHOT], []));
    }

    arm(&mut game, (player_id(), 30));
    game.caches.set_sound_ranges(ranges);

    (game, (near, far))
  });
  let pull = |is_down: bool| vec![player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }))];

  stepper.run([], 60);
  stepper.run(pull(true), 1);
  stepper.run(pull(false), 10);

  (stepper, near, far)
}

/// Ends with the tick the bullet hits, and returns it with the damage.
fn shoot(stepper: &mut SyncTestStepper, stalker: ObjectId) -> (u64, CreatureDamage) {
  let pull = |is_down: bool| vec![player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }))];
  let mut commands = pull(true);

  for _ in 0..50 {
    let tick: u64 = stepper.get_time().tick;
    let events: Vec<GameEvent> = stepper.run(std::mem::replace(&mut commands, pull(false)), 1);

    if let Some(damage) = events.into_iter().find_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == stalker => Some(damage),
      _ => None,
    }) {
      return (tick, damage);
    }
  }

  panic!("the player's bullet met no one");
}

fn recall(stepper: &SyncTestStepper, creature: ObjectId) -> Option<&CreatureMemory> {
  stepper.get_state().world.stores.memories.get(creature)
}

#[test]
fn a_stalker_shot_by_the_player_remembers_when_where_and_how_hard_until_the_shot_that_kills_it() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = facing_stalker(&ScriptModule::new("test"));

  assert!(stepper.get_state().world.stores.memories.is_empty());

  let (tick, damage): (u64, CreatureDamage) = shoot(&mut stepper, stalker);

  assert!(damage.health > 0.0, "the first hit leaves it alive");
  assert_eq!(
    recall(&stepper, stalker),
    Some(&CreatureMemory {
      stimuli: vec![Stimulus {
        subject: player_id(),
        sense: Sense::Hit,
        tick,
        position: Vec3::ZERO,
        strength: damage.hit.power,
      }],
    })
  );
  assert_eq!(
    stepper.get_state().world.stores.memories.len(),
    1,
    "no one else remembers"
  );

  let mut health: f32 = damage.health;

  while health > 0.0 {
    assert!(recall(&stepper, stalker).is_some(), "it remembers while it lives");

    stepper.run([], 20);
    health = shoot(&mut stepper, stalker).1.health;
  }

  assert!(stepper.get_state().world.stores.memories.is_empty());
}

#[test]
fn remembers_a_hit_by_the_power_a_handler_left_it_though_it_took_no_health() {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_named_before_hit_handler(
    "harmless",
    Arc::new(|_: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
      hit.power = 0.0;

      Ok(HandlerAnswer::Continue)
    }),
  );

  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = facing_stalker(&module);
  let (_, damage): (u64, CreatureDamage) = shoot(&mut stepper, stalker);

  assert_eq!(damage.harm.lost, 0.0);
  assert_eq!(
    recall(&stepper, stalker).map(|memory| memory.stimuli[0].strength),
    Some(0.0)
  );
}

/// The binder sets every object bound to it to zero health.
fn killing_binder() -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_binder(
    "killing_binder",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
      SetHealthAction { health: 0.0 }.run(api, object).expect("a creature");
    }),
  );

  module
}

/// The binder runs after health, so the death is reported next tick, but the memory goes at once.
#[test]
fn forgets_in_the_tick_a_binder_kills_it() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = facing_stalker(&killing_binder());

  shoot(&mut stepper, stalker);

  assert!(recall(&stepper, stalker).is_some());

  stepper.edit(|game, _| {
    let mut api: GameObjectApi<'_> = game.open_scripts(0);

    api.bind(stalker, "killing_binder");
    api.close();
  });

  let events: Vec<GameEvent> = stepper.run([], 1);

  assert!(!stepper.get_state().world.objects.is_alive(stalker));
  assert!(!events.iter().any(|event| matches!(event, GameEvent::Death(_))));
  assert_eq!(recall(&stepper, stalker), None);
}

#[test]
fn a_stalker_near_the_player_hears_its_shot_and_one_far_off_does_not() {
  let (stepper, near, far): (SyncTestStepper, ObjectId, ObjectId) = hear_shot(true);
  let [heard]: [Stimulus; 1] = recall(&stepper, near)
    .expect("a memory")
    .stimuli
    .clone()
    .try_into()
    .expect("the shot alone");
  // Ten times the volume left at 30 m, by the factor of weapon sounds.
  assert!((4.8..5.0).contains(&heard.strength), "{heard:?}");
  assert_eq!(
    (heard.subject, heard.sense, heard.position),
    (player_id(), Sense::Sound(SoundKind::WeaponShot), Vec3::ZERO)
  );
  assert_eq!(recall(&stepper, far), None);
}

#[test]
fn hears_alike_from_ranges_read_before_and_as_the_sound_is_made() {
  let (warm, near, _): (SyncTestStepper, ObjectId, ObjectId) = hear_shot(true);
  let (cold, ..): (SyncTestStepper, ObjectId, ObjectId) = hear_shot(false);

  assert!(recall(&warm, near).is_some());
  assert_eq!(
    GameStateDigest::of(warm.get_time().tick, warm.get_state()),
    GameStateDigest::of(cold.get_time().tick, cold.get_state())
  );
}

#[test]
fn a_creature_going_offline_forgets() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = facing_stalker(&ScriptModule::new("test"));

  shoot(&mut stepper, stalker);

  stepper.edit(|game, _| {
    game.world.objects.take_offline(stalker);
    game.apply_deferred();
  });

  assert_eq!(recall(&stepper, stalker), None);
}

#[test]
fn a_tick_striking_no_one_writes_no_memory() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = facing_stalker(&ScriptModule::new("test"));
  let (tick, _): (u64, CreatureDamage) = shoot(&mut stepper, stalker);
  let memory: CreatureMemory = recall(&stepper, stalker).expect("a memory").clone();

  stepper.run([], 100);

  assert_eq!(recall(&stepper, stalker), Some(&memory));
  assert_eq!(
    stepper.get_state().world.stores.memories.get_changed_tick(stalker),
    Some(tick)
  );
}
