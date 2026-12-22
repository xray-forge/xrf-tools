//! Monsters shove and leap at the player, and blasts throw all they reach, through the whole game.

use xrf_game_ballistics::BlastConfigs;
use xrf_game_behaviour::{AttackJump, AttackOrder, MonsterAttackConfigs};
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::CreatureShapes;
use xrf_game_config::ConfigFile;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{
  Knockdown, MovementCamera, MovementEvent, MovementMode, Mover, MoverEvent, WalkMode, WalkStance,
};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectVisual};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{
  STEP, patrol_state, player_id, record, reload, static_data_mut, walker_id, walking_state,
};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_blast_command::GameBlastCommand;
use crate::state::game_blast_error::GameBlastError;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

/// Where the player stands, within the AI map.
const PLAYER: Vec3 = Vec3::new(0.0, 0.0, 30.0);

const CONFIGS: &str = "\
[stalker]\nph_box0_center = 0, 0.9, 0\nph_box0_size = 0.35, 0.9, 0.35\nph_mass = 80\n\
[boar]\nph_box0_center = 0, 0.5, 0\nph_box0_size = 0.4, 0.5, 0.4\nph_mass = 250\nattack_params = boar_attacks\n\
[boar_attacks]\nstand_attack_0 = 0, 0.1, 1800, 0, 1, 2, -1, 1, -1, 1, 3\n\
[dog]\nph_box0_center = 0, 0.4, 0\nph_box0_size = 0.3, 0.4, 0.3\nph_mass = 40\nattack_params = dog_attacks\n\
jump_delay = 5000\njump_factor = 1.5\njump_min_distance = 2\njump_max_distance = 7\njump_max_angle = 0.6\n\
jump_max_height = 2\njump_hit_trace_range = 1.7\n\
[dog_attacks]\njump_ataka_02 = 0, 0.1, 100, 0, 0, 1, -1, 1, -1, 1, 2\n\
[gas]\nblast = 1\nblast_r = 6\nblast_impulse = 1500\nup_throw_factor = 1\nhit_type_blast = explosion\n";

/// Creates the patrol state with its player on foot at [`PLAYER`], living as its section `stalker` does, and a monster
/// of `section` online `distance` in front of it, facing it. Returns the monster too.
fn monster_state(section: &str, distance: f32) -> (GameState, ObjectId) {
  let mut state: GameState = patrol_state();
  let configs: ConfigFile = ConfigFile::parse("system.ltx", CONFIGS).expect("the configs");
  let eye: Vec3 = PLAYER + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.level.physics = walking_state().level.physics;
  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );

  let data = static_data_mut(&mut state);

  data.creature_shapes = CreatureShapes::read(&configs);
  data.monster_attacks = MonsterAttackConfigs::read(&configs);
  data.blasts = BlastConfigs::read(&configs);

  let level: Option<u8> = state.world.objects.get_level(walker_id());
  let monster: ObjectId = state
    .world
    .objects
    .create(
      ObjectRecord {
        section: String::from(section),
        direction: ObjectPlace::get_facing(Vec3::NEG_Z),
        level_vertex: None,
        ..record(
          String::from(section),
          ClsId::SmBoarW,
          PLAYER + Vec3::Z * distance,
          u16::MAX,
        )
      },
      level,
    )
    .expect("a monster");

  for id in [monster, player_id()] {
    state.world.objects.set_creature(id, ObjectCreature { health: 1.0 });
  }

  state.world.objects.bring_online(monster, 0);

  (state, monster)
}

/// Creates the command telling `attacker` to attack the player.
fn attack(attacker: ObjectId) -> GameCommand {
  GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
    attacker: attacker.get_raw(),
    target: Some(player_id().get_raw()),
  }))
}

fn blast(position: Vec3) -> GameBlastCommand {
  GameBlastCommand {
    section: String::from("gas"),
    position,
  }
}

fn feet(stepper: &LoopStepper<GameState>, id: ObjectId) -> Vec3 {
  stepper
    .get_state()
    .world
    .objects
    .get_place(id)
    .expect("a place")
    .position
}

fn mode(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn leap(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<AttackJump> {
  stepper.get_state().world.stores.attacks.get(id)?.jump
}

#[test]
fn a_boar_shoves_the_player_off_its_feet_and_away() {
  let (state, boar) = monster_state("boar", 1.5);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let mut highest: f32 = 0.0;

  stepper.step([]).expect("a step");
  stepper.step([attack(boar)]).expect("a step");

  for _ in 0..150 {
    stepper.step([]).expect("a step");
    highest = highest.max(feet(&stepper, player_id()).y);
  }

  let thrown: Vec3 = feet(&stepper, player_id()) - PLAYER;

  assert!(highest > 0.4, "rose to {highest}");
  assert!((-12.0..-5.0).contains(&thrown.z) && thrown.x.abs() < 0.1, "{thrown}");
  assert!(
    !stepper.get_state().world.stores.weapons.holders.contains(boar),
    "a monster draws no firearm"
  );
}

/// Creates the state of [`monster_state`] whose player wears a body that falls.
fn embodied_state(section: &str, distance: f32) -> (GameState, ObjectId) {
  let (mut state, monster) = monster_state(section, distance);

  state.world.objects.set_visual(
    player_id(),
    ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
  );
  state.world.objects.bring_online(player_id(), 0);

  (state, monster)
}

#[test]
fn a_boar_knocks_down_a_player_whose_body_falls_who_gets_up_away_from_it() {
  let (state, boar) = embodied_state("boar", 1.5);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let mut modes: Vec<Option<MovementMode>> = Vec::new();

  stepper.step([]).expect("a step");
  modes.push(mode(&stepper, player_id()));
  stepper.step([attack(boar)]).expect("a step");

  for _ in 0..1000 {
    let latest: Option<MovementMode> = mode(&stepper, player_id());

    if modes.last() != Some(&latest) {
      modes.push(latest);
    }

    if modes.len() == 3 {
      break;
    }

    stepper.step([]).expect("a step");
  }

  assert_eq!(
    modes,
    [MovementMode::Walk, MovementMode::Down, MovementMode::Walk].map(Some)
  );
  assert!(feet(&stepper, player_id()).z < PLAYER.z - 0.5);
}

#[test]
fn a_blast_throws_a_body_that_lies_dead_again() {
  let (mut state, _) = embodied_state("boar", 20.0);

  state
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.0 });

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let is_falling = |stepper: &LoopStepper<GameState>| {
    stepper
      .get_state()
      .world
      .stores
      .knockdowns
      .get(player_id())
      .map(Knockdown::is_falling)
  };

  for _ in 0..1000 {
    stepper.step([]).expect("a step");

    if is_falling(&stepper) == Some(false) {
      break;
    }
  }

  let lay: Vec3 = feet(&stepper, player_id());

  stepper
    .step([GameCommand::World(GameWorldCommand::Blast(blast(lay + Vec3::Z * 1.5)))])
    .expect("a step");
  stepper.step([]).expect("a step");
  assert_eq!(is_falling(&stepper), Some(true));

  for _ in 0..200 {
    stepper.step([]).expect("a step");
  }

  assert!(feet(&stepper, player_id()).z < lay.z - 0.5);
}

#[test]
fn a_dog_leaps_at_the_player_strikes_it_once_in_the_air_and_lands() {
  let (state, dog) = monster_state("dog", 5.0);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let mut landed: usize = 0;
  let mut struck_at: Option<f32> = None;

  stepper.step([]).expect("a step");
  stepper.step([attack(dog)]).expect("a step");
  assert!(leap(&stepper, dog).is_some_and(|leap| !leap.is_over));
  assert_eq!(mode(&stepper, dog), Some(MovementMode::Falling));

  for _ in 0..200 {
    let events: Vec<GameEvent> = stepper.step([]).expect("a step");

    landed += events
      .iter()
      .filter(|event| {
        matches!(
          event,
          GameEvent::Movement(MoverEvent { mover, event: MovementEvent::Landing(_) }) if *mover == dog
        )
      })
      .count();

    if struck_at.is_none() && leap(&stepper, dog).is_some_and(|leap| leap.is_over) {
      struck_at = Some(feet(&stepper, dog).distance(PLAYER));
      assert_eq!(mode(&stepper, dog), Some(MovementMode::Falling));
    }
  }

  assert!(struck_at.is_some_and(|distance| distance < 1.8), "{struck_at:?}");
  assert_eq!(landed, 1, "it rests before it leaps again");
  assert_eq!(mode(&stepper, dog), Some(MovementMode::NavWalk));
  assert!(
    feet(&stepper, player_id()).z < PLAYER.z - 0.1,
    "it pushes who it strikes"
  );
}

#[test]
fn a_leap_that_struck_no_one_is_over_once_the_dog_is_down() {
  let (mut state, dog) = monster_state("dog", 5.0);

  state.world.stores.attacks.insert(
    dog,
    AttackOrder {
      jump: Some(AttackJump {
        tick: 0,
        is_over: false,
      }),
      ..AttackOrder::new(player_id(), 0)
    },
    0,
  );

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);

  stepper.step([]).expect("a step");
  stepper.step([]).expect("a step");
  assert_eq!(leap(&stepper, dog), Some(AttackJump { tick: 0, is_over: true }));
}

#[test]
fn a_blast_throws_the_player_and_the_creatures_it_reaches_away_from_it() {
  let (state, boar) = monster_state("boar", 5.0);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let far: Vec3 = feet(&stepper, walker_id());

  stepper.step([]).expect("a step");
  stepper
    .step([GameCommand::World(GameWorldCommand::Blast(blast(
      PLAYER + Vec3::Z * 2.0,
    )))])
    .expect("a step");
  stepper.step([]).expect("a step");
  assert_eq!(mode(&stepper, boar), Some(MovementMode::Falling));

  for _ in 0..200 {
    stepper.step([]).expect("a step");
  }

  assert!(feet(&stepper, player_id()).z < PLAYER.z - 1.0);
  assert!(feet(&stepper, boar).z > PLAYER.z + 5.1);
  assert_eq!(mode(&stepper, boar), Some(MovementMode::NavWalk));
  assert_eq!(feet(&stepper, walker_id()), far, "one out of its reach stands");
}

#[test]
fn refuses_to_explode_what_does_not_and_where_no_body_can_be() {
  let (mut state, _) = monster_state("boar", 5.0);
  let section: String = String::from("stalker");

  assert_eq!(
    state.blast(GameBlastCommand {
      section: section.clone(),
      position: PLAYER,
    }),
    Err(GameBlastError::NoBlast { section })
  );
  assert!(matches!(
    state.blast(blast(Vec3::X * 1e9)),
    Err(GameBlastError::OutsidePhysics { .. })
  ));
  assert!(state.world.stores.blasts.is_empty());
}

/// Leaps, throws and blasts yet to go off are all the saved state's, so a game saved and loaded every tick plays on as
/// one that never was.
#[test]
fn leaps_and_throws_the_same_saved_every_tick() {
  let play = |is_reloaded: bool| {
    let (state, dog) = monster_state("dog", 5.0);
    let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);

    stepper.step([]).expect("a step");
    stepper.step([attack(dog)]).expect("a step");

    (0..150)
      .map(|tick| {
        if is_reloaded {
          reload(&mut stepper);
        }

        let commands: Vec<GameCommand> = match tick {
          60 => vec![GameCommand::World(GameWorldCommand::Blast(blast(PLAYER)))],
          _ => Vec::new(),
        };

        stepper.step(commands).expect("a step");

        GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
      })
      .collect::<Vec<GameStateDigest>>()
  };

  assert!(play(false) == play(true));
}
