//! Sets off explosions: their blasts near and far, in the open and behind walls, and their fragments.

use std::time::Duration;

use xrf_definition::{DefinitionLayer, DefinitionNames, DefinitionSource};
use xrf_game_contract::fixtures::damage_type_fixtures::{damage_type, damage_types};
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_contract::{Hit, SoundCue, SoundKind, SoundReference};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference, DefinitionValue};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_world::RandomStreams;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::explosion::blast_target::BlastTarget;
use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_blast::ExplosionBlast;
use crate::explosion::explosion_context::ExplosionContext;
use crate::explosion::explosion_definition::ExplosionDefinition;
use crate::explosion::explosion_definitions::ExplosionDefinitions;
use crate::explosion::explosion_fragments::ExplosionFragments;
use crate::explosion::explosion_light::ExplosionLight;
use crate::explosion::explosions::Explosions;
use crate::flight::bullet::Bullet;
use crate::flight::bullet_source::BulletSource;
use crate::tests::fixtures::{BUSH, Level, PLANK, STONE, Scene, SphereBody, materials};

const EXPLOSIONS: &str = "\
[explosion.grenade]
particles = explosions\\explosion_01
sound = boom
light.color = 1.9, 1.4, 0.5
light.range = 14
light.time = 0.85
blast.radius = 6
blast.power = 3
blast.impulse = 150
blast.up_throw = 1.2
blast.damage_type = explosion

[explosion.nail_bomb]
fragments.count = 400
fragments.speed = 100
fragments.range = 12
fragments.power = 0.3
fragments.impulse = 40
fragments.armor_piercing = 1
fragments.damage_type = bullet
";

/// Returns the names that explosions may refer to: the damage types and the sound `boom`.
fn names() -> DefinitionNames {
  let headers: String = damage_types()
    .iter()
    .map(|(_, name)| format!("[damage_type.{name}]\n"))
    .chain([String::from("[sound.boom]\n")])
    .collect();

  DefinitionLoader::new(
    DefinitionKinds::default(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("names.ltx"),
        bytes: headers.into_bytes(),
      }],
    }],
  )
  .collect_names()
}

fn read(definitions: &str) -> (ExplosionDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<ExplosionDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("explosions.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
  .with_others(names());
  let explosions: ExplosionDefinitions = ExplosionDefinitions::read(&mut loader, &refer_to_all(definitions));

  (explosions, loader.finish().iter().map(ToString::to_string).collect())
}

fn target(index: u32, feet: Vec3) -> BlastTarget {
  BlastTarget {
    object: ObjectId::of_index(index),
    feet,
    height: 1.8,
    radius: 0.35,
  }
}

fn set_off(entity: &str, level: &Level, feet: &[Vec3]) -> (Vec<Hit>, Vec<Bullet>) {
  let physics: PhysicsWorld = level.build();
  let targets: Vec<BlastTarget> = (1..).zip(feet).map(|(index, feet)| target(index, *feet)).collect();
  let mut hits: Vec<Hit> = Vec::new();
  let mut bullets: Vec<Bullet> = Vec::new();
  let explosion: Explosion = Explosion {
    entity: EntityName::new(entity),
    position: Vec3::ZERO,
    owner: ObjectId::of_index(0),
  };
  let mut explosions: Vec<Explosion> = vec![explosion.clone()];
  let mut cues: Vec<SoundCue> = Vec::new();
  let mut exploded: Vec<Explosion> = Vec::new();

  Explosions::step(
    &LoopTime::new(Duration::from_millis(10)),
    &mut ExplosionContext {
      definitions: &read(EXPLOSIONS).0,
      damage_types: &damage_types(),
      materials: &materials(),
      explosions: &mut explosions,
      random: &mut RandomStreams::new(7),
      physics: &physics,
      targets: &targets,
      hits: &mut hits,
      bullets: &mut bullets,
      cues: &mut cues,
      exploded: &mut exploded,
    },
  )
  .expect("an explosion in range");

  assert!(explosions.is_empty());
  assert_eq!(exploded, std::slice::from_ref(&explosion));
  assert_eq!(
    cues,
    if entity == "grenade" {
      vec![SoundCue {
        kind: SoundKind::Explosion,
        reference: SoundReference::Definition(String::from("boom")),
        object: explosion.owner,
        position: explosion.get_source(),
        volume: 1.0,
      }]
    } else {
      Vec::new()
    }
  );

  (hits, bullets)
}

fn explode(level: &Level, feet: &[Vec3]) -> Vec<Hit> {
  let (hits, bullets): (Vec<Hit>, Vec<Bullet>) = set_off("grenade", level, feet);

  assert!(bullets.is_empty(), "it has a blast alone");

  hits
}

#[test]
fn reads_the_explosion_of_each_entity_that_names_one_and_refuses_one_that_does_nothing() {
  let (explosions, issues): (ExplosionDefinitions, Vec<String>) = read(EXPLOSIONS);

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    explosions.get(&EntityName::new("grenade")),
    Some(&ExplosionDefinition {
      particles: Some(String::from("explosions\\explosion_01")),
      sound: sound("boom"),
      light: Some(ExplosionLight {
        color: Vec3::new(1.9, 1.4, 0.5),
        range: 14.0,
        time: 0.85,
      }),
      blast: Some(ExplosionBlast {
        radius: 6.0,
        power: 3.0,
        impulse: 150.0,
        up_throw: 1.2,
        damage_type: DefinitionReference::parse("explosion").expect("a name"),
      }),
      fragments: None,
    })
  );
  assert_eq!(
    explosions.get(&EntityName::new("nail_bomb")),
    Some(&ExplosionDefinition {
      particles: None,
      sound: None,
      light: None,
      blast: None,
      fragments: Some(ExplosionFragments {
        count: 400,
        speed: 100.0,
        range: 12.0,
        power: 0.3,
        impulse: 40.0,
        armor_piercing: 1.0,
        damage_type: DefinitionReference::parse("bullet").expect("a name"),
      }),
    })
  );
  assert_eq!(explosions.get(&EntityName::new("knife")), None);

  assert_eq!(
    read(
      "[explosion.smoke.blast]\nradius = 0\npower = 1\ndamage_type = smoke\n\
       [explosion.dud.fragments]\ncount = 0\nspeed = 1\nrange = 1\npower = 1\n[explosion.nothing]\n"
    )
    .1,
    [
      "explosions.ltx:2: failure: [explosion.smoke] blast.radius: is 0, and takes a number above 0 metres",
      "explosions.ltx:4: failure: [explosion.smoke] blast.damage_type: nothing declares [damage_type.smoke]",
      "explosions.ltx:6: failure: [explosion.dud] fragments.count: is 0, and takes a number from 1",
      "explosions.ltx:6: failure: [explosion.dud] fragments.damage_type: is missing",
      "explosions.ltx:10: failure: [explosion.nothing]: has neither a blast nor fragments, so it does nothing",
    ]
  );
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
    "whole within the body, thrown twice as hard as its definition names"
  );
  assert!(hits[0].power > hits[1].power && hits[1].power > hits[2].power);

  for hit in &hits {
    assert_eq!(hit.damage_type, damage_type("explosion"));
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

#[test]
fn throws_its_fragments_every_way_alike_each_as_a_bullet_of_its_owner() {
  let (hits, bullets): (Vec<Hit>, Vec<Bullet>) = set_off("nail_bomb", &Level::default().with_ground(), &[Vec3::X]);
  let mean: Vec3 = bullets.iter().map(|bullet| bullet.direction).sum::<Vec3>() / 400.0;

  assert!(hits.is_empty(), "it has fragments alone");
  assert_eq!(bullets.len(), 400);
  assert!(mean.length() < 0.1, "{mean}");

  for axis in Vec3::AXES {
    let spread: f32 = bullets
      .iter()
      .map(|bullet| bullet.direction.dot(axis).powi(2))
      .sum::<f32>()
      / 400.0;

    assert!((spread - 1.0 / 3.0).abs() < 0.05, "along {axis}: {spread}");
  }

  for bullet in &bullets {
    assert!(bullet.direction.is_normalized());
    assert_eq!(bullet.position, Vec3::Y * 0.1);
    assert_eq!((bullet.speed, bullet.max_distance, bullet.power), (100.0, 12.0, 0.3));
    assert_eq!(bullet.owner, ObjectId::of_index(0));
    assert_eq!(
      bullet.source,
      BulletSource::Fragment {
        entity: EntityName::new("nail_bomb")
      }
    );
  }

  assert_eq!(
    set_off("nail_bomb", &Level::default().with_ground(), &[]).1,
    bullets,
    "a replay throws them alike"
  );
}

#[test]
fn a_fragment_hits_whoever_threw_it_beside_it_and_flies_no_farther_than_its_range() {
  let mut scene: Scene = Scene::new(Level::default().with_ground().build());
  let body = |index: u32, x: f32| SphereBody {
    object: ObjectId::of_index(index),
    center: Vec3::new(x, 1.0, 0.0),
    radius: 1.0,
    material: STONE,
  };

  // The owner is 2 m away, where its own round would not hit it yet.
  scene.stand(body(0, 2.0)).stand(body(1, -5.0)).stand(body(2, 14.0));
  scene.add_bullets(set_off("nail_bomb", &Level::default().with_ground(), &[]).1);
  scene.run(60);

  let struck = |index: u32| {
    scene
      .hits
      .iter()
      .filter(|hit| {
        hit
          .target
          .is_some_and(|target| target.object == ObjectId::of_index(index))
      })
      .count()
  };

  assert!(struck(0) > struck(1), "the nearer, the more of them");
  assert!(struck(1) > 0);
  assert_eq!(struck(2), 0, "out of their range");
  assert!(scene.get_bullets().is_empty(), "all are spent");
}
