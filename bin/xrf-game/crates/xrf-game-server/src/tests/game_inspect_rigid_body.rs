use xrf_game_collision::RigidBody;
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_rigid_body::GameInspectRigidBody;

#[test]
fn tells_how_fast_an_item_falls_and_turns_and_that_it_is_about_to_rest() {
  let falling: RigidBody = RigidBody {
    velocity: Vec3::new(3.0, 0.0, 4.0),
    spin: Vec3::X * 2.0,
    ..RigidBody::default()
  };
  let calm: RigidBody = RigidBody {
    calm: 0.2,
    ..RigidBody::default()
  };

  assert_eq!(
    GameInspectRigidBody::of(&falling).describe(),
    ["falling at 5.0 m/s, turning at 2.0 rad/s"]
  );
  assert_eq!(
    GameInspectRigidBody::of(&calm).describe(),
    ["falling at 0.0 m/s, turning at 0.0 rad/s", "still for 0.2 s"]
  );
}
