//! Pins which frame of a posed motion stands a model.

use std::sync::Arc;

use xrf_editor_core::session::SessionId;
use xrf_visual::{VisualMotionBake, VisualMotionPose, VisualRestPose, VisualTransform};

use crate::pose::PosedVisualMotion;

#[test]
fn stands_a_model_in_the_frame_asked_and_in_none_the_motion_does_not_hold() {
  // Two frames of two bones, every float naming its frame and bone.
  let transforms: Vec<f32> = [0.0, 1.0, 10.0, 11.0]
    .into_iter()
    .flat_map(|value| [value; VisualTransform::FLOATS])
    .collect();
  let motion: PosedVisualMotion = PosedVisualMotion {
    model: SessionId::generate(),
    pose: Arc::new(VisualMotionPose {
      description: VisualMotionBake {
        name: String::from("idle"),
        frame_count: 2,
        bone_count: 2,
        duration: 1.0,
        speed: 1.0,
        animated_bone_count: 2,
        floats_per_bone: 2,
      },
      transforms: transforms.into(),
    }),
  };
  let names = || vec![String::from("root"), String::from("child")];
  let second: VisualRestPose = motion.stand_at(names(), 1).expect("the motion holds two frames");

  assert_eq!(second.transforms.len(), 2);
  assert_eq!(second.transforms[0].c.x, 10.0);
  assert_eq!(second.transforms[1].c.x, 11.0);
  assert!(motion.stand_at(names(), 2).is_none());
  assert!(
    motion.stand_at(Vec::new(), 0).is_none(),
    "a model without bones stands in no pose"
  );
}
