//! Monsters shove and leap at the player, and blasts throw everyone in reach.

use xrf_game_ballistics::BulletSource;
use xrf_game_behaviour::{AttackJump, AttackOrder};
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_graph::LevelId;
use xrf_game_movement::{
  Knockdown, MovementCamera, MovementEvent, MovementMode, Mover, MoverEvent, WalkMode, WalkStance,
};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectVisual};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_falls::launch;
use crate::fixtures::fixture_states::{
  patrol_state, player_id, record, static_data_mut, walker_id, walking_state, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_explode_command::GameExplodeCommand;
use crate::state::game_explosion_error::GameExplosionError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

/// Within the mesh.
const PLAYER: Vec3 = Vec3::new(0.0, 0.0, 30.0);

const CREATURES: &str = "\
[entity.stalker]\ncreature = stalker\n[entity.actor]\ncreature = actor\ninventory = actor\n[entity.boar]\ncreature = boar\n[entity.dog]\ncreature = dog\n\
[creature_inventory.actor]\nmax_weight = 50\n\
[creature.stalker]\ntype = stalker\nbody = stalker\n[creature.actor]\ntype = actor\nbody = stalker\n[creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\n\
[creature.boar]\ntype = monster\nbody = boar\nattack = boar\n[creature_body.boar]\nheight = 1\nradius = 0.4\nmass = 250\n\
[creature_attack.boar.strikes]\n1.hit.damage_type = cut\n1.hit.power = 0.1\n1.hit.impulse = 1800\n1.hit.direction = 0, 1, 2\n\
1.reach.distance = 3\n1.reach.min_yaw = -1\n1.reach.max_yaw = 1\n1.reach.min_pitch = -1\n1.reach.max_pitch = 1\n\
[creature.dog]\ntype = monster\nbody = dog\nattack = dog\n[creature_body.dog]\nheight = 0.8\nradius = 0.3\nmass = 40\n\
[creature_attack.dog.jump]\ndelay = 5\nspeed_factor = 1.5\nmin_distance = 2\nmax_distance = 7\nmax_angle = 0.6\n\
max_height = 2\nstrike_distance = 1.7\nhit.damage_type = cut\nhit.power = 0.1\nhit.impulse = 100\nhit.direction = 0, 0, 1\n\
[entity.gas]\nexplosion = gas\n[explosion.gas]\nsound = shot\n[explosion.gas.blast]\nradius = 6\npower = 1\nimpulse = 1500\nup_throw = 1\ndamage_type = explosion\n\
[entity.nails]\nexplosion = nails\n[explosion.nails.fragments]\ncount = 300\nspeed = 100\nrange = 10\npower = 0.001\ndamage_type = bullet\n";

/// The monster stands `distance` in front of the player and faces it.
fn monster_state(entity: &str, distance: f32) -> (GameState, ObjectId) {
  let mut state: GameState = patrol_state();
  let eye: Vec3 = PLAYER + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.level.physics = walking_state().level.physics;
  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );

  let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{CREATURES}"));
  let data = static_data_mut(&mut state);

  data.damage_types = definitions.damage_types;
  data.creature_shapes = definitions.creatures.shapes;
  data.monster_attacks = definitions.creatures.attacks;
  data.explosions = definitions.explosions;

  let level: Option<LevelId> = state.world.objects.get_level(walker_id());
  let monster: ObjectId = state
    .world
    .objects
    .create(
      ObjectRecord {
        direction: ObjectPlace::get_facing(Vec3::NEG_Z),
        ..record(String::from(entity), entity, PLAYER + Vec3::Z * distance)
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

fn attack(attacker: ObjectId) -> GameCommand {
  world_command(GameWorldCommand::Attack(GameAttackCommand {
    attacker: attacker.get_raw(),
    target: Some(player_id().get_raw()),
  }))
}

fn blast(position: Vec3) -> GameExplodeCommand {
  GameExplodeCommand {
    entity: EntityName::new("gas"),
    position,
  }
}

fn feet(stepper: &SyncTestStepper, id: ObjectId) -> Vec3 {
  stepper
    .get_state()
    .world
    .objects
    .get_place(id)
    .expect("a place")
    .position
}

fn mode(stepper: &SyncTestStepper, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn leap(stepper: &SyncTestStepper, id: ObjectId) -> Option<AttackJump> {
  stepper.get_state().world.stores.attacks.get(id)?.jump
}

#[test]
fn a_boar_shoves_the_player_off_its_feet_and_away() {
  let (mut stepper, boar): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| monster_state("boar", 1.5));
  let mut highest: f32 = 0.0;

  stepper.step([]);
  stepper.step([attack(boar)]);

  for _ in 0..150 {
    stepper.step([]);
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

/// The player has a body that can fall.
fn embodied_state(entity: &str, distance: f32) -> (GameState, ObjectId) {
  let (mut state, monster) = monster_state(entity, distance);

  state.world.objects.set_visual(
    player_id(),
    ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
  );
  state.world.objects.bring_online(player_id(), 0);

  (state, monster)
}

#[test]
fn a_boar_knocks_down_a_player_whose_body_falls_who_gets_up_away_from_it() {
  let (mut stepper, boar): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| embodied_state("boar", 1.5));
  let mut modes: Vec<Option<MovementMode>> = Vec::new();

  stepper.step([]);
  modes.push(mode(&stepper, player_id()));
  stepper.step([attack(boar)]);

  for _ in 0..1000 {
    let latest: Option<MovementMode> = mode(&stepper, player_id());

    if modes.last() != Some(&latest) {
      modes.push(latest);
    }

    if modes.len() == 3 {
      break;
    }

    stepper.step([]);
  }

  assert_eq!(
    modes,
    [MovementMode::Walk, MovementMode::Down, MovementMode::Walk].map(Some)
  );
  assert!(feet(&stepper, player_id()).z < PLAYER.z - 0.5);
}

#[test]
fn a_blast_throws_a_body_that_lies_dead_again() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let (mut state, _) = embodied_state("boar", 20.0);

    state
      .world
      .objects
      .set_creature(player_id(), ObjectCreature { health: 0.0 });

    state
  });
  let is_falling = |stepper: &SyncTestStepper| {
    stepper
      .get_state()
      .world
      .stores
      .knockdowns
      .get(player_id())
      .map(Knockdown::is_falling)
  };

  for _ in 0..1000 {
    stepper.step([]);

    if is_falling(&stepper) == Some(false) {
      break;
    }
  }

  let lay: Vec3 = feet(&stepper, player_id());

  stepper.step([world_command(GameWorldCommand::Explode(blast(lay + Vec3::Z * 1.5)))]);
  stepper.step([]);
  assert_eq!(is_falling(&stepper), Some(true));

  stepper.run([], 200);

  assert!(feet(&stepper, player_id()).z < lay.z - 0.5);
}

#[test]
fn a_dog_leaps_at_the_player_strikes_it_once_in_the_air_and_lands() {
  let (mut stepper, dog): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| monster_state("dog", 5.0));
  let mut landed: usize = 0;
  let mut struck_at: Option<f32> = None;

  stepper.step([]);
  stepper.step([attack(dog)]);
  assert!(leap(&stepper, dog).is_some_and(|leap| !leap.is_over));
  assert_eq!(mode(&stepper, dog), Some(MovementMode::Falling));

  for _ in 0..200 {
    let events: Vec<GameEvent> = stepper.step([]);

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
fn a_dog_launched_as_it_leaps_rises_by_both() {
  let height = |commands: &dyn Fn(ObjectId) -> Vec<GameCommand>| -> f32 {
    let (mut stepper, dog): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| monster_state("dog", 5.0));

    stepper.step([]);
    stepper.step(commands(dog));
    assert!(leap(&stepper, dog).is_some());
    stepper.run([], 5);

    feet(&stepper, dog).y
  };
  let leapt: f32 = height(&|dog| vec![attack(dog)]);
  let launched: f32 = height(&|dog| vec![attack(dog), launch(dog, 0.0, 4.0)]);

  assert!(
    launched > leapt + 0.1,
    "rose to {launched} and to {leapt} by the leap alone"
  );
}

#[test]
fn a_leap_that_struck_no_one_is_over_once_the_dog_is_down() {
  let (mut stepper, dog): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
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

    (state, dog)
  });

  stepper.step([]);
  stepper.step([]);
  assert_eq!(leap(&stepper, dog), Some(AttackJump { tick: 0, is_over: true }));
}

#[test]
fn a_blast_throws_the_player_and_the_creatures_it_reaches_away_from_it() {
  let (mut stepper, boar): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| monster_state("boar", 5.0));
  let far: Vec3 = feet(&stepper, walker_id());

  stepper.step([]);
  stepper.step([world_command(GameWorldCommand::Explode(blast(PLAYER + Vec3::Z * 2.0)))]);
  stepper.step([]);
  assert_eq!(mode(&stepper, boar), Some(MovementMode::Falling));

  stepper.run([], 200);

  assert!(feet(&stepper, player_id()).z < PLAYER.z - 1.0);
  assert!(feet(&stepper, boar).z > PLAYER.z + 5.1);
  assert_eq!(mode(&stepper, boar), Some(MovementMode::NavWalk));
  assert_eq!(feet(&stepper, walker_id()), far, "one out of its reach stands");
}

#[test]
fn refuses_to_explode_what_does_not_and_where_no_body_can_be() {
  let (mut state, _) = monster_state("boar", 5.0);
  let entity: EntityName = EntityName::new("stalker");

  assert_eq!(
    state.explode(GameExplodeCommand {
      entity: entity.clone(),
      position: PLAYER,
    }),
    Err(GameExplosionError::NoExplosion { entity })
  );
  assert!(matches!(
    state.explode(blast(Vec3::X * 1e9)),
    Err(GameExplosionError::OutsidePhysics { .. })
  ));
  assert!(state.world.stores.explosions.is_empty());
}

#[test]
fn a_blast_beside_a_leaping_dog_throws_it_and_the_player() {
  let (mut stepper, dog): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| monster_state("dog", 5.0));

  stepper.step([]);
  stepper.run([attack(dog)], 10);
  stepper.step([world_command(GameWorldCommand::Explode(blast(PLAYER + Vec3::Z * 2.0)))]);
  stepper.step([]);

  assert_eq!(mode(&stepper, dog), Some(MovementMode::Falling));
  stepper.run([], 90);
  assert!(feet(&stepper, player_id()).z < PLAYER.z - 0.5);
}

#[test]
fn an_explosion_is_shown_and_heard_once_where_it_goes_off() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| embodied_state("boar", 20.0).0);
  let position: Vec3 = PLAYER + Vec3::new(0.0, 1.0, 2.0);

  stepper.step([]);

  let explode: GameCommand = world_command(GameWorldCommand::Explode(GameExplodeCommand {
    entity: EntityName::new("gas"),
    position,
  }));
  let mut seen: Vec<Vec3> = Vec::new();
  let mut heard: Vec<SoundCue> = Vec::new();

  for commands in [vec![explode], Vec::new(), Vec::new()] {
    for event in stepper.step(commands) {
      match event {
        GameEvent::Explosion(explosion) => seen.push(explosion.position),
        GameEvent::Sound(cue) if cue.kind == SoundKind::Explosion => heard.push(cue),
        _ => {}
      }
    }
  }

  assert_eq!(seen, [position]);
  assert_eq!(heard.len(), 1);
  assert_eq!(heard[0].object, player_id());
  assert!(heard[0].position.distance(position) < 0.2, "{heard:?}");
}

#[test]
fn fragments_fly_from_the_tick_of_the_explosion_and_hit_whoever_set_it_off() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| embodied_state("boar", 20.0).0);
  let nails: EntityName = EntityName::new("nails");
  let source: BulletSource = BulletSource::Fragment { entity: nails.clone() };
  let mut struck: usize = 0;

  stepper.step([]);

  let explode: GameCommand = world_command(GameWorldCommand::Explode(GameExplodeCommand {
    entity: nails,
    position: PLAYER + Vec3::new(0.0, 1.0, 2.0),
  }));

  for commands in std::iter::once(vec![explode]).chain((0..20).map(|_| Vec::new())) {
    for event in stepper.step(commands) {
      let GameEvent::Bullet(hit) = event else {
        continue;
      };

      assert_eq!((&hit.source, hit.owner), (&source, player_id()));
      struck += usize::from(hit.target.is_some_and(|target| target.object == player_id()));
    }

    if struck == 0 {
      assert!(
        !stepper.get_state().world.stores.bullets.is_empty(),
        "they are in flight"
      );
    }
  }

  assert!(struck > 0);
  assert!(stepper.get_state().world.stores.bullets.is_empty(), "all are spent");
}
