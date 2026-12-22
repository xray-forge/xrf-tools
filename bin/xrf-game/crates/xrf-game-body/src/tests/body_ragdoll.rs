//! Holds how a skeleton falls limp and is laid under a motion again.

use std::f32::consts::FRAC_PI_2;
use std::iter;

use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::RigidBodyState;

use crate::fixtures::fixture_skeletons::FixtureSkeletons;
use crate::model::body_model::BodyModel;
use crate::pose::pose_sampler::PoseSampler;
use crate::ragdoll::body_fit::BodyFit;
use crate::ragdoll::body_ragdoll::BodyRagdoll;

fn model() -> BodyModel {
  BodyModel::new(FixtureSkeletons::skeleton())
}

/// The fixture's bones at their binds, moved by `place`.
fn stand(model: &BodyModel, place: Mat4) -> Vec<Mat4> {
  model
    .pose(&PoseSampler::default(), Vec3::ZERO, Vec3::ZERO)
    .into_iter()
    .map(|bone| place * bone)
    .collect()
}

fn lie(ragdoll: &BodyRagdoll, bones: &[Mat4]) -> Vec<RigidBodyState> {
  ragdoll
    .find_places(bones)
    .into_iter()
    .map(RigidBodyState::from)
    .collect()
}

fn assert_near(left: &[Mat4], right: &[Mat4]) {
  assert_eq!(left.len(), right.len());

  for (bone, (left, right)) in iter::zip(left, right).enumerate() {
    assert!(left.abs_diff_eq(*right, 1e-4), "bone {bone}: {left} is not {right}");
  }
}

// The root has no shape, so the spine stands for its part, and the head hangs from it.
#[test]
fn makes_a_part_of_each_solid_bone() {
  let model: BodyModel = model();
  let ragdoll: &BodyRagdoll = model.get_ragdoll().expect("a ragdoll");

  assert_eq!(ragdoll.get_shape().count_parts(), 2);
  assert_eq!([0, 1, 2].map(|bone| ragdoll.get_part(bone)), [0, 0, 1]);
}

#[test]
fn stands_every_bone_as_its_part_does() {
  let model: BodyModel = model();
  let ragdoll: &BodyRagdoll = model.get_ragdoll().expect("a ragdoll");
  let held: Vec<Mat4> = stand(&model, Mat4::IDENTITY);
  let fallen: Vec<Mat4> = stand(
    &model,
    Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), Vec3::new(3.0, 0.5, -2.0)),
  );

  assert_near(&ragdoll.pose(&lie(ragdoll, &fallen), &held), &fallen);
}

#[test]
fn stands_as_held_by_parts_of_another_ragdoll() {
  let model: BodyModel = model();
  let ragdoll: &BodyRagdoll = model.get_ragdoll().expect("a ragdoll");
  let stood: Vec<Mat4> = stand(&model, Mat4::IDENTITY);
  let lying: Vec<RigidBodyState> = lie(ragdoll, &stand(&model, Mat4::from_rotation_x(FRAC_PI_2)));

  assert_near(&ragdoll.pose(&lying[1..], &stood), &stood);
}

#[test]
fn lays_a_pose_over_the_body_it_covers_best() {
  let model: BodyModel = model();
  let ragdoll: &BodyRagdoll = model.get_ragdoll().expect("a ragdoll");
  let stood: Vec<Mat4> = stand(&model, Mat4::IDENTITY);
  let place: Mat4 = Mat4::from_rotation_translation(Quat::from_rotation_y(1.2), Vec3::new(3.0, 0.0, -2.0));
  let BodyFit { position, yaw, apart } = ragdoll.fit(&stood, &lie(ragdoll, &stand(&model, place)));

  assert!((yaw - 1.2).abs() < 1e-3, "{yaw}");
  assert!(position.abs_diff_eq(Vec3::new(3.0, 0.0, -2.0), 1e-3), "{position}");
  assert!(apart < 1e-2, "{apart}");
}

#[test]
fn blends_from_one_pose_to_another_by_its_mass_centre() {
  let model: BodyModel = model();
  let ragdoll: &BodyRagdoll = model.get_ragdoll().expect("a ragdoll");
  let from: Vec<Mat4> = stand(
    &model,
    Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), Vec3::Y * 0.3),
  );
  let to: Vec<Mat4> = stand(&model, Mat4::IDENTITY);
  let center = |bones: &[Mat4]| ragdoll.find_center(&lie(ragdoll, bones));

  assert_near(&ragdoll.blend(&from, &to, 0.0), &from);
  assert_near(&ragdoll.blend(&from, &to, 1.0), &to);

  let half: Vec3 = center(&ragdoll.blend(&from, &to, 0.5));

  assert!(half.abs_diff_eq((center(&from) + center(&to)) / 2.0, 1e-4), "{half}");
}
