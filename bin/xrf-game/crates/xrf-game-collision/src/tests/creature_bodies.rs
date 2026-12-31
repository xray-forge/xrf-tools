//! Checks the upright capsule made of each creature body.

use std::sync::Arc;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_contract::DamageTypeKind;
use xrf_game_contract::fixtures::damage_type_fixtures::damage_type_names;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::ObstaclePart;

use crate::creature::creature_bodies::CreatureBodies;
use crate::creature::creature_body_definition::CreatureBodyDefinition;
use crate::creature::creature_shape::CreatureShape;

fn read(definitions: &str) -> (CreatureBodies, DefinitionIssues) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<CreatureBodyDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("bodies.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
  .with_others(damage_type_names());
  let bodies: CreatureBodies = CreatureBodies::read(&mut loader);

  (bodies, loader.finish())
}

#[test]
fn makes_a_form_of_each_body() {
  let (bodies, issues): (CreatureBodies, DefinitionIssues) = read(
    "[creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\ncrash_damage_type = impact\n\
     [creature_body.boar]\nheight = 1.2\nradius = 0.55\nmass = 250\nknockdown_speed = 2\nkilling_impulse_factor = 12\n\
     crash_damage_type = impact\ninjurious_crash_damage_type = burn\n[creature_body.crow]\nheight = 0.5\nradius = 0.2\nmass = 2\n",
  );
  let stalker: Arc<CreatureShape> = bodies.find("stalker").expect("the stalker's");
  let boar: Arc<CreatureShape> = bodies.find("boar").expect("the boar's");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    [
      stalker.height,
      stalker.radius,
      stalker.mass,
      stalker.knockdown_speed,
      stalker.fatal_factor
    ],
    [
      1.8,
      0.35,
      80.0,
      CreatureShape::KNOCKDOWN_SPEED,
      CreatureShape::FATAL_FACTOR
    ],
    "a body stands as one of no body where it says nothing"
  );
  assert_eq!((boar.knockdown_speed, boar.fatal_factor), (2.0, 12.0));
  assert!(bodies.find("dog").is_none());

  for (body, crash, injurious) in [
    ("stalker", Some("impact"), Some("impact")),
    ("boar", Some("impact"), Some("burn")),
    ("crow", None, None),
  ] {
    let shape: Arc<CreatureShape> = bodies.find(body).expect("a body");
    let name = |damage_type: &Option<DefinitionReference<DamageTypeKind>>| {
      damage_type.as_ref().map(|name| name.get_name().to_owned())
    };

    assert_eq!(name(&shape.crash_damage_type).as_deref(), crash, "{body}");
    assert_eq!(name(&shape.injurious_crash_damage_type).as_deref(), injurious, "{body}");
  }
}

#[test]
fn fails_a_body_lower_than_it_is_wide() {
  let issues: DefinitionIssues = read("[creature_body.dog]\nheight = 0.8\nradius = 0.5\nmass = 40\n").1;
  let told: Vec<String> = issues.iter().map(ToString::to_string).collect();

  assert_eq!(issues.count_failures(), 1, "{told:?}");
  assert!(told[0].contains("height: is less than its width of 1"), "{told:?}");
}

fn assert_capsule(body: &CreatureBodyDefinition, center_height: f32, half_height: f32) {
  let ObstaclePart::Capsule {
    center,
    rotation,
    half_height: actual_half_height,
    radius,
  } = CreatureShape::create_capsule(body)
  else {
    panic!("expect a capsule of {body:?}");
  };

  assert!(
    center.abs_diff_eq(Vec3::Y * center_height, 1e-6) && rotation == Quat::IDENTITY,
    "{center}"
  );
  assert!((actual_half_height - half_height).abs() < 1e-6, "{actual_half_height}");
  assert_eq!(radius, body.radius);
}

#[test]
fn stands_a_capsule_on_its_feet_unless_its_middle_is_elsewhere() {
  let stalker: CreatureBodyDefinition = CreatureBodyDefinition {
    height: 1.8,
    radius: 0.35,
    center_height: None,
    mass: 80.0,
    knockdown_speed: 0.8,
    killing_impulse_factor: 6.0,
    crash_damage_type: None,
    injurious_crash_damage_type: None,
  };

  assert_capsule(&stalker, 0.9, 0.55);
  assert_capsule(
    &CreatureBodyDefinition {
      center_height: Some(0.2),
      ..stalker.clone()
    },
    0.2,
    0.55,
  );
  assert_capsule(&CreatureBodyDefinition { height: 0.7, ..stalker }, 0.35, 0.005);
}
