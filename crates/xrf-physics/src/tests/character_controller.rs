use xrf_math::glam::Vec3;

use crate::character::character_controller_id::CharacterControllerId;
use crate::character::character_controller_settings::CharacterControllerSettings;
use crate::character::character_controller_state::CharacterControllerState;
use crate::character::ground_state::GroundState;
use crate::tests::fixtures::{STEP, walk};
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

#[test]
fn actor_dropped_above_the_floor_lands_and_stands() {
  let mut world: PhysicsWorld = Form::default().add_floor().build();
  let controller: CharacterControllerId = world
    .create_character(&CharacterControllerSettings::default(), Vec3::new(0.0, 2.0, 0.0))
    .expect("the character");
  let state: CharacterControllerState = walk(&mut world, controller, Vec3::ZERO, 200);

  assert_eq!(state.ground, GroundState::OnGround);
  assert!(state.feet.y.abs() < 0.05, "the feet stand at {}", state.feet.y);
}

#[test]
fn actor_walks_the_floor_at_its_speed() {
  let mut world: PhysicsWorld = Form::default().add_floor().build();
  let controller: CharacterControllerId = world
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("the character");
  let state: CharacterControllerState = walk(&mut world, controller, Vec3::new(0.0, 0.0, 3.0), 100);

  assert_eq!(state.ground, GroundState::OnGround);
  assert!(
    (state.feet.z - 3.0).abs() < 0.05,
    "the character walked to {}",
    state.feet.z
  );
}

#[test]
fn actor_climbs_what_xray_climbs_and_stops_at_what_it_does_not() {
  for (height, is_climbed) in [(0.3, true), (0.5, true), (0.6, false), (0.9, false)] {
    let mut world: PhysicsWorld = Form::default().add_floor().add_platform(height).build();
    let controller: CharacterControllerId = world
      .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
      .expect("the character");
    let state: CharacterControllerState = walk(&mut world, controller, Vec3::new(3.6, 0.0, 0.0), 200);

    assert_eq!(
      (state.feet.y - height).abs() < 0.05,
      is_climbed,
      "a {height} m platform: the feet end at {:?}",
      state.feet
    );
  }
}

#[test]
fn actor_walks_through_bushes_but_not_walls_or_actor_obstacles() {
  for (material, is_passed) in [
    (Form::BUSH, true),
    (Form::ACID, true),
    (Form::SOLID, false),
    (Form::ACTOR_OBSTACLE, false),
  ] {
    let mut world: PhysicsWorld = Form::default()
      .made_of(Form::SOLID)
      .add_floor()
      .made_of(material)
      .add_wall(2.0)
      .build();
    let controller: CharacterControllerId = world
      .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
      .expect("the character");
    let state: CharacterControllerState = walk(&mut world, controller, Vec3::new(3.6, 0.0, 0.0), 200);

    assert_eq!(
      state.feet.x > 3.0,
      is_passed,
      "material {material}: the feet end at {:?}",
      state.feet
    );
  }
}

#[test]
fn names_the_material_the_actor_stands_on() {
  const MUD: u16 = 5;
  const CONCRETE: u16 = 9;

  let mut world: PhysicsWorld = Form::default()
    .made_of(MUD)
    .add_floor()
    .made_of(CONCRETE)
    .add_platform(0.3)
    .build();
  let controller: CharacterControllerId = world
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("the character");

  assert_eq!(walk(&mut world, controller, Vec3::ZERO, 10).ground_material, Some(MUD));
  assert_eq!(
    walk(&mut world, controller, Vec3::new(2.0, 0.0, 0.0), 200).ground_material,
    Some(CONCRETE)
  );
}

#[test]
fn names_the_passable_material_the_actor_stands_in_until_it_walks_out() {
  for (material, is_named) in [(Form::WATER, true), (Form::ACID, false)] {
    let mut world: PhysicsWorld = Form::default()
      .made_of(Form::SOLID)
      .add_floor()
      .made_of(material)
      .add_quad(
        [
          Vec3::new(-5.0, 0.5, -5.0),
          Vec3::new(5.0, 0.5, -5.0),
          Vec3::new(5.0, 0.5, 5.0),
          Vec3::new(-5.0, 0.5, 5.0),
        ],
        Vec3::Y,
      )
      .build();
    let controller: CharacterControllerId = world
      .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
      .expect("the character");
    let wading: CharacterControllerState = walk(&mut world, controller, Vec3::ZERO, 10);

    assert_eq!(wading.ground_material, Some(Form::SOLID), "material {material}");
    assert_eq!(
      wading.passable_material,
      is_named.then_some(material),
      "material {material}"
    );
    assert_eq!(
      walk(&mut world, controller, Vec3::new(3.6, 0.0, 0.0), 200).passable_material,
      None,
      "material {material}: out of it"
    );
  }
}

#[test]
fn crouches_under_a_ceiling_and_stands_only_where_there_is_room() {
  let mut world: PhysicsWorld = Form::default()
    .add_floor()
    .add_quad(
      [
        Vec3::new(2.0, 1.5, -5.0),
        Vec3::new(2.0, 1.5, 5.0),
        Vec3::new(12.0, 1.5, 5.0),
        Vec3::new(12.0, 1.5, -5.0),
      ],
      Vec3::NEG_Y,
    )
    .build();
  let controller: CharacterControllerId = world
    .create_character(&CharacterControllerSettings::default(), Vec3::ZERO)
    .expect("the character");

  // Standing, the 1.5 m ceiling stops it; crouched to `ph_box1`'s 1.34 m, it goes under.
  assert!(walk(&mut world, controller, Vec3::new(3.0, 0.0, 0.0), 100).feet.x < 2.0);
  assert!(world.reshape_character(controller, 1.34).expect("a crouch"));
  assert!(walk(&mut world, controller, Vec3::new(3.0, 0.0, 0.0), 100).feet.x > 4.0);
  assert!(!world.reshape_character(controller, 1.8).expect("no room to stand"));

  // Out the far side it stands up again, its feet where they were.
  let crouched: CharacterControllerState = walk(&mut world, controller, Vec3::new(3.0, 0.0, 0.0), 300);

  assert!(crouched.feet.x > 12.5, "{:?}", crouched.feet);
  assert!(world.reshape_character(controller, 1.8).expect("room to stand"));
  assert!(
    world
      .get_character(controller)
      .expect("the character")
      .feet
      .abs_diff_eq(crouched.feet, 1e-3)
  );
}

#[test]
fn finds_the_ground_below_a_point() {
  let world: PhysicsWorld = Form::default().add_floor().add_platform(0.5).build();

  assert_eq!(
    world.find_ground(Vec3::new(0.0, 3.0, 0.0), 10.0).expect("a ray"),
    Some(0.0)
  );
  assert_eq!(
    world.find_ground(Vec3::new(5.0, 3.0, 0.0), 10.0).expect("a ray"),
    Some(0.5)
  );
  assert_eq!(world.find_ground(Vec3::new(50.0, 3.0, 0.0), 10.0).expect("a ray"), None);
}

/// A walker placed beside a 0.2 m step and moved onto its edge holds what a walker made again on its feet holds, as a
/// load makes it, and the two step on bit for bit. Jolt's update alone leaves the contacts of its step-up, which stand
/// it on the edge where a walker made there reads in the air.
#[test]
fn a_character_made_again_where_one_moved_to_moves_on_bit_for_bit_as_it() {
  let build = || Form::default().add_floor().add_platform(0.2).build();
  let velocity: Vec3 = Vec3::new(3.6, 0.0, 0.4);
  let mut placed_world: PhysicsWorld = build();
  let placed: CharacterControllerId = placed_world
    .create_character(&CharacterControllerSettings::default(), Vec3::new(1.9, 0.0, 0.3))
    .expect("the character");
  let moved: CharacterControllerState = placed_world.move_character(placed, velocity, STEP).expect("a move");
  let mut again_world: PhysicsWorld = build();
  let again: CharacterControllerId = again_world
    .create_character(&CharacterControllerSettings::default(), moved.feet)
    .expect("the character");

  for tick in 0..100 {
    let first: CharacterControllerState = placed_world.get_character(placed).expect("the placed character");
    let second: CharacterControllerState = again_world.get_character(again).expect("the character made again");

    assert_eq!(
      first.feet.to_array().map(f32::to_bits),
      second.feet.to_array().map(f32::to_bits),
      "the feet at tick {tick}"
    );
    assert_eq!(first, second, "tick {tick}");

    placed_world.move_character(placed, velocity, STEP).expect("a move");
    again_world.move_character(again, velocity, STEP).expect("a move");
  }
}
