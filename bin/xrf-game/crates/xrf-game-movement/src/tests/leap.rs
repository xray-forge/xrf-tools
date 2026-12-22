use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{
  CharacterControllerSettings, ObstacleMotion, ObstaclePart, ObstaclePlace, ObstacleShape, PhysicsWorld,
};

use crate::fall::jump_arc::JumpArc;
use crate::fall::leap::Leap;
use crate::tests::fixture_levels::floor;

/// Where the prey's hips are.
const GOAL: Vec3 = Vec3::new(0.0, 0.9, 5.0);

fn find(physics: &PhysicsWorld, haste: f32) -> Option<Vec3> {
  Leap::find(
    physics,
    &CharacterControllerSettings {
      height: 1.0,
      ..CharacterControllerSettings::default()
    },
    Vec3::ZERO,
    GOAL,
    haste,
  )
  .expect("a leap in range")
}

#[test]
fn leaps_at_its_goal_faster_and_flatter_the_more_haste_it_makes() {
  let physics: PhysicsWorld = floor();
  let slow: Vec3 = find(&physics, 1.0).expect("a free way");
  let fast: Vec3 = find(&physics, 2.0).expect("a free way");

  assert!(fast.z > 1.9 * slow.z && fast.y < slow.y, "{slow} and {fast}");

  // Gravity brings it down to the goal.
  let seconds: f32 = JumpArc::find_slowest_seconds(GOAL);
  let end: Vec3 = slow * seconds + PhysicsWorld::GRAVITY * seconds * seconds / 2.0;

  assert!(end.abs_diff_eq(GOAL, 1e-3), "{end}");
}

#[test]
fn leaps_through_nothing_that_stands_in_its_way_but_its_prey() {
  let leaps_past = |distance: f32| {
    let mut physics: PhysicsWorld = floor();
    let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
      center: Vec3::Y,
      rotation: Quat::IDENTITY,
      half_extents: Vec3::new(1.0, 1.0, 0.1),
    }])
    .expect("a wall");

    physics
      .create_obstacle(
        &shape,
        ObstacleMotion::Static,
        ObstaclePlace {
          position: Vec3::Z * distance,
          rotation: Quat::IDENTITY,
        },
      )
      .expect("the wall stands");

    find(&physics, 1.5).is_some()
  };

  assert!(!leaps_past(2.5), "a wall between");
  assert!(leaps_past(GOAL.z), "what stands where the prey does");
}
