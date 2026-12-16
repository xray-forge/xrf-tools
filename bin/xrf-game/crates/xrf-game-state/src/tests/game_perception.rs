//! Holds what creatures remember through the tick's whole step: a stalker the player shoots remembers the shot's hit as
//! its guards left it until it dies, by a hit or by a script, or goes offline, a save keeps it, and a tick that strikes
//! no one leaves it as it was. One standing near hears the shot, and steps on alike from caches cold or warm.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_archive::StateReadNote;
use xrf_game_behaviour::{CreatureMemory, Sense, Stimulus};
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_contract::{Hit, SoundKind, WeaponCommand};
use xrf_game_health::CreatureDamage;
use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_game_sound::SoundRangeCache;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{SHOT, add_shooter, add_shooter_at, arm, armed_state, run};
use crate::fixtures::fixture_states::{LEVEL, STEP, player_control, player_id};
use crate::script::game_object_api::GameObjectApi;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_function::ScriptFunction;
use crate::script::script_module::ScriptModule;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// The armed player, its rifle drawn, looking along `+z` at a living stalker whose spine stands in its line of fire.
fn facing_stalker(module: &ScriptModule) -> (LoopStepper<GameState>, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (player_id(), 30));
  game.hooks = ResolvedHooks::resolve(module).expect("the script's hooks");
  game.world.objects.set_visual(
    stalker,
    ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
  );
  // The fixture's spine box stands a metre up, so the player's eye at the origin looks through its middle.
  game.world.objects.teleport_to(
    stalker,
    ObjectPlace {
      position: Vec3::new(0.0, -1.0, 5.0),
      direction: Vec3::ZERO,
      level: Some(LEVEL),
      game_vertex: Some(0),
      level_vertex: Some(0),
    },
    TeleportCause::Pose,
  );

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  run(&mut stepper, Vec::new(), 60);

  (stepper, stalker)
}

/// Metres the rifle's shot carries to creatures in these tests.
const SHOT_RANGE: f32 = 60.0;

/// The armed player, its rifle drawn and its shot carrying [`SHOT_RANGE`], firing at nothing with a stalker 30 m aside
/// and another 80 m; the shot's range read before it where `is_warm`. Answers the game after the shot, and the two.
fn hear_shot(is_warm: bool) -> (LoopStepper<GameState>, ObjectId, ObjectId) {
  let mut game: GameState = armed_state();
  let near: ObjectId = add_shooter_at(&mut game, 30.0);
  let far: ObjectId = add_shooter_at(&mut game, 80.0);
  let mut ranges: SoundRangeCache = SoundRangeCache::new(Arc::new(FixtureSoundRanges::new([(SHOT, SHOT_RANGE)])));

  if is_warm {
    create_test_pool(1).install(|| ranges.prefetch([SHOT]));
  }

  arm(&mut game, (player_id(), 30));
  game.caches.set_sound_ranges(ranges);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let pull = |is_down: bool| vec![player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }))];

  run(&mut stepper, Vec::new(), 60);
  run(&mut stepper, pull(true), 1);
  run(&mut stepper, pull(false), 10);

  (stepper, near, far)
}

/// Pulls the player's trigger once and steps to the end of the tick its bullet strikes `stalker` in, answering that
/// tick and what the hit did.
fn shoot(stepper: &mut LoopStepper<GameState>, stalker: ObjectId) -> (u64, CreatureDamage) {
  let pull = |is_down: bool| vec![player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }))];
  let mut commands = pull(true);

  for _ in 0..50 {
    let tick: u64 = stepper.get_time().tick;
    let events: Vec<GameEvent> = run(stepper, std::mem::replace(&mut commands, pull(false)), 1);

    if let Some(damage) = events.into_iter().find_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == stalker => Some(damage),
      _ => None,
    }) {
      return (tick, damage);
    }
  }

  panic!("the player's bullet met no one");
}

fn recall(stepper: &LoopStepper<GameState>, creature: ObjectId) -> Option<&CreatureMemory> {
  stepper.get_state().world.stores.memories.get(creature)
}

#[test]
fn a_stalker_shot_by_the_player_remembers_when_where_and_how_hard_until_the_shot_that_kills_it() {
  let (mut stepper, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&ScriptModule::default());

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

    run(&mut stepper, Vec::new(), 20);
    health = shoot(&mut stepper, stalker).1.health;
  }

  assert!(stepper.get_state().world.stores.memories.is_empty());
}

#[test]
fn remembers_a_hit_by_the_power_its_guard_left_it_though_it_took_no_health() {
  let mut module: ScriptModule = ScriptModule::default();

  module.set_function(
    "CAI_Stalker__BeforeHitCallback",
    ScriptFunction::BeforeHit(Arc::new(|_: &mut GameObjectApi<'_>, hit: &mut Hit| {
      hit.power = 0.0;

      true
    })),
  );

  let (mut stepper, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&module);
  let (_, damage): (u64, CreatureDamage) = shoot(&mut stepper, stalker);

  assert_eq!(damage.lost, 0.0);
  assert_eq!(
    recall(&stepper, stalker).map(|memory| memory.stimuli[0].strength),
    Some(0.0)
  );
}

/// A module whose `killing_binder` class takes every object bound to it to no health.
fn killing_binder() -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::default();

  module.set_function(
    "killing_binder",
    ScriptFunction::Binder(Arc::new(
      |api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
        api.set_health(object, 0.0);
      },
    )),
  );

  module
}

/// A binder runs after health's step, so the death it makes is told only the next tick; the memory goes in its own.
#[test]
fn forgets_in_the_tick_a_binder_kills_it() {
  let (mut stepper, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&killing_binder());

  shoot(&mut stepper, stalker);

  assert!(recall(&stepper, stalker).is_some());

  stepper
    .restore(stepper.get_time().tick, |game: &mut GameState| {
      let mut api: GameObjectApi<'_> = game.open_scripts(0);

      api.bind(stalker, "killing_binder");
      api.close();

      Ok(())
    })
    .expect("the binder bound");

  let events: Vec<GameEvent> = run(&mut stepper, Vec::new(), 1);

  assert!(!stepper.get_state().world.objects.is_alive(stalker));
  assert!(!events.iter().any(|event| matches!(event, GameEvent::Death(_))));
  assert_eq!(recall(&stepper, stalker), None);
}

#[test]
fn a_stalker_near_the_player_hears_its_shot_and_one_far_off_does_not() {
  let (stepper, near, far): (LoopStepper<GameState>, ObjectId, ObjectId) = hear_shot(true);
  let [heard]: [Stimulus; 1] = recall(&stepper, near)
    .expect("a memory")
    .stimuli
    .clone()
    .try_into()
    .expect("the shot alone");
  // Ten times what is left of the volume at its 30 m and little more, by the factor of weapons' sounds.
  assert!((4.8..5.0).contains(&heard.strength), "{heard:?}");
  assert_eq!(
    (heard.subject, heard.sense, heard.position),
    (player_id(), Sense::Sound(SoundKind::WeaponShot), Vec3::ZERO)
  );
  assert_eq!(recall(&stepper, far), None);
}

#[test]
fn hears_alike_from_ranges_read_before_and_as_the_sound_is_made() {
  let (warm, near, _): (LoopStepper<GameState>, ObjectId, ObjectId) = hear_shot(true);
  let (cold, ..): (LoopStepper<GameState>, ObjectId, ObjectId) = hear_shot(false);

  assert!(recall(&warm, near).is_some());
  assert_eq!(
    GameStateDigest::of(warm.get_time().tick, warm.get_state()),
    GameStateDigest::of(cold.get_time().tick, cold.get_state())
  );
}

#[test]
fn a_save_keeps_what_a_creature_was_struck_by_and_heard() {
  let (mut struck, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&ScriptModule::default());

  shoot(&mut struck, stalker);
  assert_saved(struck, stalker);

  let (heard, near, _): (LoopStepper<GameState>, ObjectId, ObjectId) = hear_shot(true);

  assert_saved(heard, near);
}

/// Saves `stepper`'s game, has `stalker` forget, and checks the save loaded back gives what it remembered.
fn assert_saved(mut stepper: LoopStepper<GameState>, stalker: ObjectId) {
  let tick: u64 = stepper.get_time().tick;
  let digest: GameStateDigest = GameStateDigest::of(tick, stepper.get_state());
  let memory: CreatureMemory = recall(&stepper, stalker).expect("a memory").clone();
  let body: Vec<u8> = {
    let state: &GameState = stepper.get_state();

    state
      .take_saved()
      .encode(&state.static_data.get_state_keys())
      .expect("a save")
  };

  stepper
    .restore(tick, |game: &mut GameState| {
      game.world.stores.memories.remove(stalker);

      let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body)?;

      assert!(notes.is_empty(), "{notes:?}");

      game.load_saved(saved)
    })
    .expect("loaded");

  assert_eq!(recall(&stepper, stalker), Some(&memory));
  assert_eq!(GameStateDigest::of(tick, stepper.get_state()), digest);
}

#[test]
fn a_creature_going_offline_forgets() {
  let (mut stepper, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&ScriptModule::default());

  shoot(&mut stepper, stalker);

  stepper
    .restore(stepper.get_time().tick, |game: &mut GameState| {
      game.world.objects.take_offline(stalker);
      game.apply_deferred();

      Ok(())
    })
    .expect("offline");

  assert_eq!(recall(&stepper, stalker), None);
}

#[test]
fn a_tick_striking_no_one_writes_no_memory() {
  let (mut stepper, stalker): (LoopStepper<GameState>, ObjectId) = facing_stalker(&ScriptModule::default());
  let (tick, _): (u64, CreatureDamage) = shoot(&mut stepper, stalker);
  let memory: CreatureMemory = recall(&stepper, stalker).expect("a memory").clone();

  run(&mut stepper, Vec::new(), 100);

  assert_eq!(recall(&stepper, stalker), Some(&memory));
  assert_eq!(
    stepper.get_state().world.stores.memories.get_changed_tick(stalker),
    Some(tick)
  );
}
