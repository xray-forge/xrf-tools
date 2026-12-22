use xrf_math::glam::{Quat, Vec3};

use crate::character::character_controller_id::CharacterControllerId;
use crate::character::character_controller_settings::CharacterControllerSettings;
use crate::character::character_controller_state::CharacterControllerState;
use crate::character::ground_state::GroundState;
use crate::obstacle::obstacle_id::ObstacleId;
use crate::obstacle::obstacle_motion::ObstacleMotion;
use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::tests::fixtures::walk;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

/// Walking speed along +Z, metres a second.
const AHEAD: Vec3 = Vec3::new(0.0, 0.0, 3.0);

/// A box standing on the floor, `size` across, its own origin at its foot.
fn crate_of(size: Vec3) -> ObstacleShape {
  ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::new(0.0, size.y / 2.0, 0.0),
    rotation: Quat::IDENTITY,
    half_extents: size / 2.0,
  }])
  .expect("a crate")
}

/// Where its origin stands, unturned.
fn at(position: Vec3) -> ObstaclePlace {
  ObstaclePlace {
    position,
    rotation: Quat::IDENTITY,
  }
}

/// A floor and a character standing at its origin.
fn floor_with_character() -> (PhysicsWorld, CharacterControllerId) {
  let mut world: PhysicsWorld = Form::default().add_floor().build();
  let character: CharacterControllerId = world
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("the character");

  (world, character)
}

#[test]
fn a_box_stops_a_walking_character_until_it_is_removed() {
  let (mut world, character) = floor_with_character();
  let obstacle: ObstacleId = world
    .create_obstacle(
      &crate_of(Vec3::new(1.0, 1.8, 1.0)),
      ObstacleMotion::Static,
      at(Vec3::new(0.0, 0.0, 1.5)),
    )
    .expect("the crate");
  let stopped: CharacterControllerState = walk(&mut world, character, AHEAD, 100);

  assert!(
    stopped.feet.z < 1.0,
    "the character walked into the crate to {}",
    stopped.feet.z
  );

  world.remove_obstacle(obstacle).expect("removed");

  let passed: CharacterControllerState = walk(&mut world, character, AHEAD, 100);

  assert!(
    passed.feet.z > 2.5,
    "the character stopped at {} with no crate",
    passed.feet.z
  );
}

#[test]
fn climbs_onto_a_low_box_and_finds_ground_on_its_top() {
  let (mut world, character) = floor_with_character();

  world
    .create_obstacle(
      &crate_of(Vec3::new(2.0, 0.3, 2.0)),
      ObstacleMotion::Static,
      at(Vec3::new(0.0, 0.0, 2.5)),
    )
    .expect("the crate");

  let state: CharacterControllerState = walk(&mut world, character, AHEAD, 90);

  assert_eq!(state.ground, GroundState::OnGround);
  assert!((state.feet.y - 0.3).abs() < 0.05, "the feet stand at {}", state.feet.y);
  assert_eq!(state.ground_material, None, "an obstacle names no game material");

  let ground: f32 = world
    .find_ground(Vec3::new(0.0, 1.0, 2.5), 2.0)
    .expect("a probe")
    .expect("ground");

  assert!((ground - 0.3).abs() < 1e-3, "the ground stands at {ground}");
}

#[test]
fn a_kinematic_capsule_blocks_where_it_was_last_placed() {
  let (mut world, character) = floor_with_character();
  let stalker: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Capsule {
    center: Vec3::new(0.0, 0.9, 0.0),
    rotation: Quat::IDENTITY,
    half_height: 0.55,
    radius: 0.35,
  }])
  .expect("a stalker's form");
  let obstacle: ObstacleId = world
    .create_obstacle(&stalker, ObstacleMotion::Kinematic, at(Vec3::new(5.0, 0.0, 1.5)))
    .expect("the stalker");

  world
    .place_obstacle(obstacle, at(Vec3::new(0.0, 0.0, 1.5)))
    .expect("placed");

  let stopped: CharacterControllerState = walk(&mut world, character, AHEAD, 100);

  assert!(
    stopped.feet.z < 1.15,
    "the character walked into the stalker to {}",
    stopped.feet.z
  );

  world
    .place_obstacle(obstacle, at(Vec3::new(5.0, 0.0, 1.5)))
    .expect("placed");

  let passed: CharacterControllerState = walk(&mut world, character, AHEAD, 100);

  assert!(
    passed.feet.z > 2.5,
    "the character stopped at {} after the stalker left",
    passed.feet.z
  );
}

#[test]
fn level_rays_pass_an_obstacle() {
  let (mut world, _) = floor_with_character();

  world
    .create_obstacle(
      &crate_of(Vec3::new(1.0, 1.8, 1.0)),
      ObstacleMotion::Static,
      at(Vec3::new(0.0, 0.0, 1.5)),
    )
    .expect("the crate");

  let eye: Vec3 = Vec3::new(0.0, 1.0, 0.0);

  assert_eq!(
    world.cast_solid_ray(eye, Vec3::new(0.0, 0.0, 5.0)).expect("a ray"),
    None
  );
  assert!(
    world
      .cast_level_ray(eye, Vec3::new(0.0, 0.0, 5.0))
      .expect("a ray")
      .is_empty()
  );
}

#[test]
fn refuses_a_form_of_no_parts_or_a_flat_part() {
  assert!(ObstacleShape::new(&[]).is_err());
  assert!(
    ObstacleShape::new(&[ObstaclePart::Box {
      center: Vec3::ZERO,
      rotation: Quat::IDENTITY,
      half_extents: Vec3::new(0.5, 0.0, 0.5),
    }])
    .is_err()
  );
  assert_eq!(crate_of(Vec3::ONE).get_parts(), 1);
}

#[test]
fn a_character_passes_through_its_own_obstacle_and_no_other() {
  let mut world: PhysicsWorld = Form::default().add_floor().build();
  let [own, other]: [ObstacleId; 2] = [0.0, 2.0].map(|z| {
    world
      .create_obstacle(
        &crate_of(Vec3::new(0.7, 1.8, 0.7)),
        ObstacleMotion::Kinematic,
        at(Vec3::new(0.0, 0.0, z)),
      )
      .expect("a body")
  });
  let mut walk_as = |own_obstacle: ObstacleId| {
    let settings: CharacterControllerSettings = CharacterControllerSettings {
      own_obstacle: Some(own_obstacle),
      ..CharacterControllerSettings::default()
    };
    let character: CharacterControllerId = world
      .create_character(&settings, Vec3::new(0.0, 0.0, 0.8))
      .expect("the character");

    walk(&mut world, character, AHEAD, 100).feet.z
  };

  assert!(walk_as(own) < 1.5, "stopped by the other");
  assert!(walk_as(other) > 3.0, "walked through its own");
}

#[test]
fn has_room_for_a_character_clear_of_walls_and_obstacles_but_its_own() {
  let mut world: PhysicsWorld = Form::default().add_floor().build();
  let own: ObstacleId = world
    .create_obstacle(
      &crate_of(Vec3::new(1.0, 1.8, 1.0)),
      ObstacleMotion::Kinematic,
      at(Vec3::new(0.0, 0.01, 0.0)),
    )
    .expect("a body");
  let has_room = |own_obstacle: Option<ObstacleId>, feet: Vec3| {
    world
      .has_room(
        &CharacterControllerSettings {
          own_obstacle,
          ..CharacterControllerSettings::default()
        },
        feet,
      )
      .expect("an answer")
  };

  let beside: Vec3 = Vec3::new(1.5, 0.01, 0.0);

  assert!(has_room(None, beside));
  assert!(!has_room(None, beside.with_x(0.6)), "in the obstacle");
  assert!(has_room(Some(own), beside.with_x(0.6)), "in its own");
  assert!(!has_room(None, beside.with_y(-0.5)), "in the floor");
}
