//! Stands each creature body in X-Ray's AI character form, an upright capsule.

use std::sync::Arc;

use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::ObstaclePart;

use crate::creature::creature_bodies::CreatureBodies;
use crate::creature::creature_body_definition::CreatureBodyDefinition;
use crate::creature::creature_shape::CreatureShape;

/// The bodies `definitions` defines, with the issues their reading raised.
fn read(definitions: &str) -> (CreatureBodies, DefinitionIssues) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("bodies.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let bodies: CreatureBodies = CreatureBodies::read(&mut loader);

  (bodies, loader.finish())
}

#[test]
fn makes_a_form_of_each_body() {
  let (bodies, issues): (CreatureBodies, DefinitionIssues) = read(
    "[creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\n\
     [creature_body.boar]\nheight = 1.2\nradius = 0.55\nmass = 250\nknockdown_speed = 2\nkilling_impulse_factor = 12\n",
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
}

#[test]
fn fails_a_body_lower_than_it_is_wide() {
  let issues: DefinitionIssues = read("[creature_body.dog]\nheight = 0.8\nradius = 0.5\nmass = 40\n").1;
  let told: Vec<String> = issues.iter().map(ToString::to_string).collect();

  assert_eq!(issues.count_failures(), 1, "{told:?}");
  assert!(told[0].contains("height: is less than its width of 1"), "{told:?}");
}

/// Asserts `body` gives an upright capsule whose middle is `center_height` over the feet, of `half_height`.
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
  };

  assert_capsule(&stalker, 0.9, 0.55);
  assert_capsule(
    &CreatureBodyDefinition {
      center_height: Some(0.2),
      ..stalker
    },
    0.2,
    0.55,
  );
  assert_capsule(&CreatureBodyDefinition { height: 0.7, ..stalker }, 0.35, 0.005);
}
