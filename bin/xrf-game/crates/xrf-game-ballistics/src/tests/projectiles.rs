//! Flies projectiles: their arc, bounces and rest, their engine and fuses, and what a blast sets off.

use std::time::Duration;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_contract::fixtures::damage_type_fixtures::damage_type_names;
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstacleId, ObstacleMotion, ObstaclePart, ObstaclePlace, ObstacleShape, PhysicsWorld};

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_definition::ExplosionDefinition;
use crate::explosion::explosion_definitions::ExplosionDefinitions;
use crate::projectile::projectile::Projectile;
use crate::projectile::projectile_context::ProjectileContext;
use crate::projectile::projectile_definition::ProjectileDefinition;
use crate::projectile::projectile_definitions::ProjectileDefinitions;
use crate::projectile::projectile_step::ProjectileStep;
use crate::projectile::projectiles::Projectiles;
use crate::tests::fixtures::{Level, STONE, SphereBodies, SphereBody};

const DEFINITIONS: &str = "\
[projectile.grenade]
radius = 0.05
spin = 360
detonation_power = 2
fuse.time = 2.5

[projectile.bolt]
radius = 0.05
fuse.time = 5

[projectile.round]
radius = 0.05
fuse.on_contact = true
fuse.time = 10

[projectile.rocket]
radius = 0.05
is_facing_flight = true
fuse.on_contact = true
engine.time = 1
engine.acceleration = 40
engine.lift = 19.62

[explosion.grenade]
blast.radius = 6
blast.power = 3
blast.damage_type = explosion

[explosion.round]
blast.radius = 6
blast.power = 3
blast.damage_type = explosion
";

const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);

fn read(definitions: &str) -> (ProjectileDefinitions, ExplosionDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<ProjectileDefinition>()
      .with::<ExplosionDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("projectiles.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
  .with_others(damage_type_names());
  let projectiles: ProjectileDefinitions = ProjectileDefinitions::read(&mut loader, &refer_to_all(definitions));
  let explosions: ExplosionDefinitions = ExplosionDefinitions::read(&mut loader, &refer_to_all(definitions));

  (
    projectiles,
    explosions,
    loader.finish().iter().map(ToString::to_string).collect(),
  )
}

/// One projectile thrown through a level at 60 steps a second, by an owner whose body is a sphere.
struct Flight {
  definitions: ProjectileDefinitions,
  exploding: ExplosionDefinitions,
  projectiles: Store<Projectile, Online>,
  objects: ObjectRegistry,
  physics: PhysicsWorld,
  bodies: SphereBodies,
  explosions: Vec<Explosion>,
  time: LoopTime,
  id: ObjectId,
  /// Positions after each step.
  path: Vec<Vec3>,
  /// Steps until it ended; `None` while it flies.
  ended: Option<u64>,
}

impl Flight {
  fn owner() -> ObjectId {
    ObjectId::of_index(900)
  }

  fn throw(entity: &str, physics: PhysicsWorld, velocity: Vec3) -> Self {
    let (definitions, exploding, issues) = read(DEFINITIONS);
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let mut projectiles: Store<Projectile, Online> = Store::default();
    let id: ObjectId = objects
      .create_in_play(
        &EntityName::new(entity),
        ObjectPlace {
          position: EYE,
          direction: Vec3::ZERO,
          level: None,
          game_vertex: None,
        },
      )
      .expect("an object");

    assert_eq!(issues, Vec::<String>::new());
    projectiles.insert(id, Projectile::new(Self::owner(), velocity, 0), 0);

    Self {
      definitions,
      exploding,
      projectiles,
      objects,
      physics,
      bodies: SphereBodies::default(),
      explosions: Vec::new(),
      time: LoopTime::new(Duration::from_micros(16_667)),
      id,
      path: Vec::new(),
      ended: None,
    }
  }

  fn with_body(mut self, object: ObjectId, center: Vec3) -> Self {
    self.bodies.0.push(SphereBody {
      object,
      center,
      radius: 0.5,
      material: STONE,
    });
    self
  }

  fn run(&mut self, steps: u64) -> &mut Self {
    for _ in 0..steps {
      let step: ProjectileStep = Projectiles::step(
        &self.time,
        &mut ProjectileContext {
          definitions: &self.definitions,
          exploding: &self.exploding,
          projectiles: &mut self.projectiles,
          objects: &self.objects,
          physics: &self.physics,
          targets: &self.bodies,
          explosions: &mut self.explosions,
        },
      )
      .expect("a step");

      for (id, motion) in step.moved {
        let place: ObjectPlace = self.objects.get_place(id).expect("a place");

        self.objects.move_to(
          id,
          ObjectPlace {
            position: motion.position,
            direction: motion.direction,
            ..place
          },
        );
        self.path.push(motion.position);
      }

      if !step.ended.is_empty() {
        self.ended = Some(self.time.tick);
      }

      self.time.tick += 1;
    }

    self
  }

  fn get(&self) -> &Projectile {
    self.projectiles.get(self.id).expect("the projectile")
  }

  fn get_place(&self) -> ObjectPlace {
    self.objects.get_place(self.id).expect("a place")
  }
}

fn ground() -> PhysicsWorld {
  Level::default().with_ground().build()
}

#[test]
fn a_thrown_grenade_flies_an_arc_and_tumbles() {
  let mut flight: Flight = Flight::throw("grenade", ground(), Vec3::new(4.0, 6.0, 0.0));

  flight.run(30);

  // v·t + g·t²/2 after half a second.
  let expected: Vec3 = EYE + Vec3::new(2.0, 3.0 - 0.5 * 19.62 * 0.25, 0.0);

  assert!(
    flight.get_place().position.abs_diff_eq(expected, 0.01),
    "{}",
    flight.get_place().position
  );
  assert!((flight.get_place().direction.x.abs() - std::f32::consts::PI).abs() < 0.01);
  assert!(!flight.get().has_bounced);
}

#[test]
fn a_bolt_bounces_lower_each_time_and_comes_to_rest_on_the_ground() {
  let mut flight: Flight = Flight::throw("bolt", ground(), Vec3::new(3.0, 0.0, 0.0));

  flight.run(240);

  let highest_after_first: f32 = flight
    .path
    .iter()
    .skip_while(|position| position.y > 0.1)
    .map(|position| position.y)
    .fold(0.0, f32::max);
  let rest: Vec3 = flight.get_place().position;

  // A bounce of 0.3 of the speed rises to 0.09 of the fall.
  assert!((0.1..0.3).contains(&highest_after_first), "{highest_after_first}");
  assert!(flight.get().is_resting, "{:?}", flight.get());
  assert_eq!(flight.get().velocity, Vec3::ZERO);
  assert!((0.05..0.07).contains(&rest.y) && (1.0..4.0).contains(&rest.x), "{rest}");
  assert_eq!(flight.ended, None);
}

#[test]
fn a_bolt_settles_in_a_ditch_whose_sides_are_too_steep_to_hold_it() {
  for degrees in [30.0_f32, 45.0, 60.0] {
    let mut flight: Flight = Flight::throw(
      "bolt",
      Level::default().with_ditch(degrees.to_radians()).build(),
      Vec3::X,
    );

    flight.run(200);
    assert!(flight.get().is_resting, "{degrees}: {:?}", flight.get());

    let rest: Vec3 = flight.get_place().position;

    flight.run(30);
    assert_eq!(flight.get_place().position, rest, "{degrees}");
  }
}

#[test]
fn a_lying_bolt_falls_when_what_it_lies_on_is_taken() {
  let mut physics: PhysicsWorld = ground();
  let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    half_extents: Vec3::splat(0.5),
  }])
  .expect("a crate");
  let place: ObstaclePlace = ObstaclePlace {
    position: Vec3::Y * 0.5,
    rotation: Quat::IDENTITY,
  };
  let support: ObstacleId = physics
    .create_obstacle(&shape, ObstacleMotion::Static, place)
    .expect("an obstacle");
  let mut flight: Flight = Flight::throw("bolt", physics, Vec3::ZERO);

  flight.run(120);
  assert!(flight.get().is_resting && flight.get_place().position.y > 1.0);

  flight.physics.remove_obstacle(support).expect("removed");
  flight.run(120);
  assert!(flight.get().is_resting && flight.get_place().position.y < 0.1);
}

#[test]
fn a_grenade_comes_back_off_a_wall() {
  let mut flight: Flight = Flight::throw(
    "grenade",
    Level::default().with_ground().with_wall(3.0, STONE).build(),
    Vec3::new(20.0, 2.0, 0.0),
  );

  flight.run(12);

  assert!(flight.get().velocity.x < -5.0, "{:?}", flight.get());
  assert!(
    flight.path.iter().all(|position| position.x < 3.0 - 0.04),
    "{:?}",
    flight.path
  );
}

#[test]
fn a_time_fuse_explodes_a_lying_grenade_and_ends_a_bolt_quietly() {
  let mut grenade: Flight = Flight::throw("grenade", ground(), Vec3::X);
  let mut bolt: Flight = Flight::throw("bolt", ground(), Vec3::X);

  grenade.run(200);
  bolt.run(400);

  assert_eq!(grenade.ended, Some(150), "2.5 seconds of 60 steps");
  assert_eq!(
    grenade.explosions,
    vec![Explosion {
      entity: EntityName::new("grenade"),
      position: grenade.get_place().position,
      owner: Flight::owner(),
    }]
  );
  assert_eq!(bolt.ended, Some(300));
  assert!(bolt.explosions.is_empty() && bolt.projectiles.is_empty());
}

#[test]
fn a_contact_fuse_explodes_at_the_wall() {
  let mut flight: Flight = Flight::throw(
    "round",
    Level::default().with_ground().with_wall(5.0, STONE).build(),
    Vec3::X * 60.0,
  );

  flight.run(30);

  assert_eq!(flight.explosions.len(), 1);
  assert!(flight.ended.is_some_and(|tick| tick < 6), "{:?}", flight.ended);
  assert!(
    (flight.explosions[0].position.x - 4.945).abs() < 0.01,
    "{:?}",
    flight.explosions
  );
}

#[test]
fn a_projectile_hits_another_body_but_leaves_its_owner_first() {
  let other: ObjectId = ObjectId::of_index(901);
  let mut flight: Flight = Flight::throw("grenade", ground(), Vec3::X * 20.0)
    .with_body(Flight::owner(), EYE + Vec3::X)
    .with_body(other, EYE + Vec3::new(4.0, -0.3, 0.0));

  flight.run(15);

  let farthest: f32 = flight.path.iter().map(|position| position.x).fold(0.0, f32::max);

  assert!((3.3..3.5).contains(&farthest), "{farthest}");
  assert!(
    flight.get().has_bounced && flight.get().velocity.x < 0.0,
    "{:?}",
    flight.get()
  );
}

#[test]
fn an_engine_speeds_a_rocket_up_until_it_burns_out_and_it_points_along_its_flight() {
  let mut flight: Flight = Flight::throw("rocket", ground(), Vec3::X * 5.0);

  flight.run(12);

  let burning: Projectile = *flight.get();

  assert!((burning.velocity.x - 13.0).abs() < 0.05, "{burning:?}");
  assert!(burning.velocity.y.abs() < 0.01, "its lift carries it: {burning:?}");
  assert!(
    flight
      .get_place()
      .direction
      .abs_diff_eq(ObjectPlace::get_pitched_facing(burning.velocity), 1e-6)
  );
  assert!(
    burning
      .find_burn_left(
        flight.definitions.get(&EntityName::new("rocket")).expect("a rocket"),
        &flight.time
      )
      .is_some_and(|left| !left.is_zero())
  );

  // It leaves the level, 40 m across, before the engine burns out, and explodes nowhere.
  flight.run(60);
  assert!(flight.ended.is_some() && flight.explosions.is_empty());
}

#[test]
fn an_engine_drives_a_rocket_from_a_standstill_where_it_points() {
  let mut flight: Flight = Flight::throw("rocket", ground(), Vec3::ZERO);

  flight.run(12);

  assert!((flight.get().velocity.z - 8.0).abs() < 0.05, "{:?}", flight.get());
}

#[test]
fn a_projectile_too_fast_for_the_world_is_lost_quietly() {
  let mut flight: Flight = Flight::throw("grenade", ground(), Vec3::X * 1e9);

  flight.run(1);

  assert!(flight.ended.is_some() && flight.explosions.is_empty());
}

#[test]
fn a_blast_sets_off_a_grenade_only_when_strong_enough() {
  let mut flight: Flight = Flight::throw("grenade", ground(), Vec3::X);
  let other: ObjectId = ObjectId::of_index(901);
  let grenade: ProjectileDefinition = flight
    .definitions
    .get(&EntityName::new("grenade"))
    .cloned()
    .expect("a grenade");
  let mut projectile: Projectile = *flight.get();

  assert!(!Projectiles::detonate(&mut projectile, &grenade, 1.9, other));
  assert_eq!(projectile, *flight.get());
  assert!(Projectiles::detonate(&mut projectile, &grenade, 2.0, other));

  flight.projectiles.insert(flight.id, projectile, 0);
  flight.run(1);

  assert_eq!(flight.explosions.len(), 1);
  assert_eq!(flight.explosions[0].owner, other);
}

#[test]
fn a_fuse_of_no_time_or_contact_is_refused() {
  let (_, _, issues) = read("[projectile.stone]\nradius = 0.1\n");

  assert!(
    issues.iter().any(|issue| issue.contains("so it never ends")),
    "{issues:?}"
  );
}

#[test]
fn a_launched_round_comes_down_on_the_point_it_is_raised_for() {
  let (definitions, _, _) = read(DEFINITIONS);
  let find = |entity: &str, offset: Vec3, speed: f32| -> Option<Vec3> {
    definitions
      .get(&EntityName::new(entity))
      .expect("a projectile")
      .find_launch_direction(offset, speed)
  };

  for target in [Vec3::new(18.0, 0.3, 0.0), Vec3::new(9.0, 3.0, 4.0)] {
    let direction: Vec3 = find("round", target - EYE, 20.0).expect("within reach");
    let mut flight: Flight = Flight::throw("round", ground(), direction * 20.0);

    assert!(direction.is_normalized() && direction.y > (target - EYE).normalize().y);
    flight.run(90);

    let nearest: f32 = flight
      .path
      .windows(2)
      .map(|ends| {
        let way: Vec3 = ends[1] - ends[0];
        let share: f32 = ((target - ends[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0);

        target.distance(ends[0] + way * share)
      })
      .fold(f32::MAX, f32::min);

    assert!(nearest < 0.05, "it passes {target} at {nearest} m");
  }

  assert_eq!(find("round", Vec3::X * 60.0, 20.0), None, "out of reach");
  assert_eq!(
    find("rocket", Vec3::X * 5.0, 20.0),
    None,
    "its engine makes the flight no arc"
  );
}
