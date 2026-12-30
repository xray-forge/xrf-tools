//! Sets off blasts near and far, in the open and behind walls.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_contract::Hit;
use xrf_game_contract::fixtures::damage_type_fixtures::{damage_type, damage_type_names, damage_types};
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference, DefinitionValue};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_context::BlastContext;
use crate::blast::blast_definition::BlastDefinition;
use crate::blast::blast_definitions::BlastDefinitions;
use crate::blast::blast_target::BlastTarget;
use crate::blast::blasts::Blasts;
use crate::tests::fixtures::{BUSH, Level, PLANK, STONE, materials};

const BLASTS: &str = "\
[blast.grenade]
radius = 6
power = 3
impulse = 150
up_throw = 1.2
damage_type = explosion
";

fn read(definitions: &str) -> (BlastDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<BlastDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("blasts.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );
  let blasts: BlastDefinitions = BlastDefinitions::read(&mut loader, &refer_to_all(definitions));

  (
    blasts,
    loader
      .finish_among(&damage_type_names())
      .iter()
      .map(ToString::to_string)
      .collect(),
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

fn explode(level: &Level, feet: &[Vec3]) -> Vec<Hit> {
  let physics: PhysicsWorld = level.build();
  let targets: Vec<BlastTarget> = (1..).zip(feet).map(|(index, feet)| target(index, *feet)).collect();
  let mut hits: Vec<Hit> = Vec::new();
  let mut blasts: Vec<Blast> = vec![Blast {
    entity: EntityName::new("grenade"),
    position: Vec3::ZERO,
    owner: ObjectId::of_index(0),
  }];

  Blasts::step(BlastContext {
    definitions: &read(BLASTS).0,
    damage_types: &damage_types(),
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
fn reads_the_blast_of_each_entity_that_names_one_and_refuses_one_without_a_reach_or_a_damage_type() {
  let (blasts, issues): (BlastDefinitions, Vec<String>) = read(BLASTS);

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    blasts.get(&EntityName::new("grenade")),
    Some(&BlastDefinition {
      radius: 6.0,
      power: 3.0,
      impulse: 150.0,
      up_throw: 1.2,
      damage_type: DefinitionReference::parse("explosion").expect("a name"),
    })
  );
  assert_eq!(blasts.get(&EntityName::new("knife")), None);

  assert_eq!(
    read("[blast.smoke]\nradius = 0\npower = 1\ndamage_type = smoke\n[blast.dud]\nradius = 1\npower = 1\n").1,
    [
      "blasts.ltx:2: failure: [blast.smoke] radius: is 0, and takes a number above 0 metres",
      "blasts.ltx:4: failure: [blast.smoke] damage_type: nothing declares [damage_type.smoke]",
      "blasts.ltx:5: failure: [blast.dud] damage_type: is missing",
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
