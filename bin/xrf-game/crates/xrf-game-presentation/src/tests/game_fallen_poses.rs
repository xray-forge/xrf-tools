use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_world::WorldObjectKey;

use crate::visual::game_fallen_poses::GameFallenPoses;

/// One bone `x` metres along, in engine space.
fn bones(x: f32) -> Arc<[Mat4]> {
  Arc::from([Mat4::from_translation(Vec3::new(x, 0.0, 1.0))])
}

#[test]
fn blends_a_body_between_two_ticks_in_its_own_space() {
  let mut poses: GameFallenPoses = GameFallenPoses::default();
  let stand: Mat4 = Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0));
  let drawn: Arc<[Mat4]> = poses
    .draw(WorldObjectKey::new(3), stand, Some(&bones(2.0)), &bones(4.0), 0.25)
    .bones;

  assert!(
    drawn[0].w_axis.truncate().abs_diff_eq(Vec3::new(1.5, 0.0, -1.0), 1e-6),
    "{drawn:?}"
  );
}

#[test]
fn draws_one_that_lies_by_the_bones_it_was_until_it_moves_or_leaves() {
  let mut poses: GameFallenPoses = GameFallenPoses::default();
  let lying: Arc<[Mat4]> = bones(2.0);
  let draw = |poses: &mut GameFallenPoses, transform: Mat4| {
    let bones: Arc<[Mat4]> = poses
      .draw(WorldObjectKey::new(3), transform, Some(&lying), &lying, 0.5)
      .bones;

    poses.finish();

    bones
  };
  let first: Arc<[Mat4]> = draw(&mut poses, Mat4::IDENTITY);

  assert!(Arc::ptr_eq(&first, &draw(&mut poses, Mat4::IDENTITY)));
  assert!(!Arc::ptr_eq(&first, &draw(&mut poses, Mat4::from_translation(Vec3::X))));

  let again: Arc<[Mat4]> = draw(&mut poses, Mat4::IDENTITY);

  poses.finish();
  assert!(
    !Arc::ptr_eq(&again, &draw(&mut poses, Mat4::IDENTITY)),
    "forgotten once a frame left it out"
  );
}
