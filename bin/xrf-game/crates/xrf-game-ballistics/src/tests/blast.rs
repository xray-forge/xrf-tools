//! Sets blasts off by bodies near and far, in the open and behind walls.

use xrf_game_config::ConfigFile;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_config::BlastConfig;
use crate::blast::blast_configs::BlastConfigs;
use crate::blast::blast_context::BlastContext;
use crate::blast::blast_target::BlastTarget;
use crate::blast::blasts::Blasts;
use crate::tests::fixtures::{BUSH, Level, PLANK, STONE, materials};

fn configs() -> BlastConfigs {
  BlastConfigs::read(
    &ConfigFile::parse(
      "system.ltx",
      "[grenade]\nblast = 3\nblast_r = 6\nblast_impulse = 150\nup_throw_factor = 1.2\nhit_type_blast = explosion\n\
       [smoke]\nblast_r = 0\n[broken]\nblast_r = 5\nhit_type_blast = noise\n[knife]\ncost = 5\n",
    )
    .expect("the configs"),
  )
}

fn target(index: u32, feet: Vec3) -> BlastTarget {
  BlastTarget {
    object: ObjectId::of_index(index),
    feet,
    height: 1.8,
    radius: 0.35,
  }
}

/// Sets a grenade off at the origin of `level` and returns its hits on bodies standing at `feet`.
fn explode(level: &Level, feet: &[Vec3]) -> Vec<Hit> {
  let physics: PhysicsWorld = level.build();
  let targets: Vec<BlastTarget> = (1..).zip(feet).map(|(index, feet)| target(index, *feet)).collect();
  let mut hits: Vec<Hit> = Vec::new();
  let mut blasts: Vec<Blast> = vec![Blast {
    section: String::from("grenade"),
    position: Vec3::ZERO,
    owner: ObjectId::of_index(0),
  }];

  Blasts::step(BlastContext {
    configs: &configs(),
    materials: &materials(),
    blasts: &mut blasts,
    physics: &physics,
    targets: &targets,
    hits: &mut hits,
  })
  .expect("a blast in range");

  assert!(blasts.is_empty());

  hits
}

#[test]
fn reads_what_explodes_and_leaves_what_does_not() {
  let configs: BlastConfigs = configs();

  assert_eq!(
    configs.get("grenade"),
    Some(&BlastConfig {
      radius: 6.0,
      power: 3.0,
      impulse: 150.0,
      up_throw: 1.2,
      kind: HitKind::Explosion,
    })
  );

  for section in ["smoke", "broken", "knife"] {
    assert_eq!(configs.get(section), None, "{section}");
  }
}

#[test]
fn hits_bodies_in_reach_harder_the_nearer_and_throws_them_away_and_up() {
  let hits: Vec<Hit> = explode(
    &Level::default().with_ground(),
    &[
      Vec3::ZERO,
      Vec3::new(2.0, 0.0, 0.0),
      Vec3::new(5.0, 0.0, 0.0),
      Vec3::new(9.0, 0.0, 0.0),
    ],
  );

  assert_eq!(hits.len(), 3, "the farthest is out of reach");
  assert_eq!(
    (hits[0].power, hits[0].impulse),
    (3.0, 300.0),
    "whole within the body, thrown twice as hard as its section names"
  );
  assert!(hits[0].power > hits[1].power && hits[1].power > hits[2].power);

  for hit in &hits {
    assert!((hit.impulse / hit.power - 100.0).abs() < 1e-3, "both fall alike");
    assert!(
      hit.direction.is_normalized() && hit.direction.y > 0.6,
      "{}",
      hit.direction
    );
  }

  assert!(hits[2].direction.x > 0.5, "{}", hits[2].direction);
}

#[test]
fn stops_at_walls_by_what_they_are_made_of() {
  let power = |material: Option<u16>| {
    let level: Level = Level::default().with_ground();
    let level: Level = match material {
      Some(material) => level.with_wall(1.0, material),
      None => level,
    };

    explode(&level, &[Vec3::new(3.0, 0.0, 0.0)])
      .first()
      .map_or(0.0, |hit| hit.power)
  };
  let open: f32 = power(None);

  assert_eq!(power(Some(STONE)), 0.0);
  assert!((power(Some(BUSH)) - open).abs() < 1e-5);
  assert!((power(Some(PLANK)) - 0.8 * open).abs() < 1e-4);
}
