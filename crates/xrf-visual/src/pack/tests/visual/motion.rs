//! Holds what a baked motion reports about itself: the frames it poses, and how long playing them takes.

use xrf_error::XrfResult;
use xrf_ogf::fixtures::OgfSkeletonFixture;
use xrf_ogf::{OgfBone, OgfBoneIkData};
use xrf_skeleton::{SkeletonMotion, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone};

use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::tests::fixtures::{bones, vector};
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motion_baker::VisualMotionBaker;
use crate::pack::visual::motion::visual_motion_pose::VisualMotionPose;

/// The measured case behind the reported duration: `s98b_reload` of the extended tree's
/// `ceasar_hand_am98b_hud_animation.omf`.
const RELOAD_FRAMES: u32 = 269;
const RELOAD_SPEED: f32 = 1.2;

/// One bone's held run: a rotation key and an offset, with the flags that say to read only those.
fn held_run() -> (u8, Vec<u8>) {
  // `FL_R_KEY_ABSENT`, so the bone stores one key rather than one per frame, and no checksum precedes it.
  (1 << 1, vec![0; 8 + 12])
}

/// One bone's keyed run over `count` frames: a checksum and a stream each, then the scale and offset to dequantise by.
fn keyed_run(count: u32) -> (u8, Vec<u8>) {
  let count: usize = count as usize;

  // `FL_T_KEY_PRESENT | FL_T_KEY_16_IS_BIT`, so both streams store one key a frame rather than one in total.
  ((1 << 0) | (1 << 2), vec![0; 4 + count * 8 + 4 + count * 6 + 12 + 12])
}

/// Assembles bone runs into a motion, each led by its flags.
fn motion(count: u32, runs: &[(u8, Vec<u8>)]) -> SkeletonMotionPayload {
  SkeletonMotionPayload {
    label: String::from("stale_label"),
    count,
    keys: runs
      .iter()
      .flat_map(|(flags, bytes)| std::iter::once(*flags).chain(bytes.iter().copied()))
      .collect(),
  }
}

/// The speed the engine plays a stored one at, which the bake's duration divides by.
fn played(speed: f32) -> f32 {
  definition("s98b_reload", speed).get_playback_speed()
}

fn definition(name: &str, speed: f32) -> SkeletonMotionDefinition {
  SkeletonMotionDefinition {
    name: String::from(name),
    flags: 0,
    bone_or_part: 0,
    motion: 0,
    speed,
    power: 1.0,
    accrue: 2.0,
    falloff: 2.0,
    marks: Vec::new(),
  }
}

/// A flat skeleton of the named bones, bound where they stand, and one partition naming them in order.
fn flat_skeleton(names: &[&str]) -> (Vec<OgfBone>, Vec<OgfBoneIkData>, Vec<SkeletonPart>) {
  let skeleton: Vec<OgfBone> = bones(&names.iter().map(|it| (*it, "")).collect::<Vec<(&str, &str)>>()).bones;
  let binds: Vec<OgfBoneIkData> = names
    .iter()
    .map(|_| OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0)))
    .collect();
  let parts: Vec<SkeletonPart> = vec![SkeletonPart {
    name: String::from("default"),
    bones: names
      .iter()
      .enumerate()
      .map(|(index, name)| SkeletonPartBone {
        name: String::from(*name),
        run: index as u32,
      })
      .collect(),
  }];

  (skeleton, binds, parts)
}

/// Poses a motion onto a flat skeleton of the named bones.
fn try_bake(payload: &SkeletonMotionPayload, names: &[&str], speed: f32) -> XrfResult<VisualMotionPose> {
  let (skeleton, binds, parts) = flat_skeleton(names);
  let motion: SkeletonMotion = SkeletonMotion {
    definition: definition("s98b_reload", speed),
    payload: payload.clone(),
  };

  VisualMotionBaker::bake(&skeleton, &binds, &parts, &motion)
}

fn bake_keyed(count: u32, speed: f32) -> VisualMotionPose {
  try_bake(&motion(count, &[keyed_run(count)]), &["wpn_body"], speed).expect("expect a one bone motion to bake")
}

fn bake_held(count: u32, speed: f32) -> VisualMotionPose {
  try_bake(&motion(count, &[held_run()]), &["wpn_body"], speed).expect("expect a one bone motion to bake")
}

#[test]
fn reports_the_frame_span_when_the_motion_plays_at_the_sample_rate() {
  let posed: VisualMotionPose = bake_keyed(RELOAD_FRAMES, 1.0);

  assert_eq!(posed.description.frame_count, RELOAD_FRAMES);
  assert_eq!(posed.description.speed, 1.0);
  assert_eq!(
    posed.description.duration,
    RELOAD_FRAMES as f32 / (SkeletonMotionPayload::SAMPLE_FPS * played(1.0))
  );
}

#[test]
fn reports_a_faster_motion_as_taking_less_time_than_its_frames_span() {
  // The engine divides the frame span by the speed it keeps of 1.2, 1.19936, so 269 frames take 7.476 seconds rather
  // than 8.97.
  let posed: VisualMotionPose = bake_keyed(RELOAD_FRAMES, RELOAD_SPEED);

  assert_eq!(
    posed.description.frame_count, RELOAD_FRAMES,
    "expect the frames to be untouched"
  );
  assert_eq!(posed.description.speed, RELOAD_SPEED);
  assert_eq!(
    posed.description.duration,
    RELOAD_FRAMES as f32 / (SkeletonMotionPayload::SAMPLE_FPS * played(RELOAD_SPEED))
  );
  assert!(
    (posed.description.duration - 7.476).abs() < 0.001,
    "unexpected duration: {}",
    posed.description.duration
  );
}

#[test]
fn reports_a_speed_that_cannot_scale_playback_as_the_frame_span() {
  // A stored zero would divide the span by nothing; the bake still reports the speed the file carries, so the two
  // together say the duration is a fallback rather than a measurement.
  let posed: VisualMotionPose = bake_keyed(RELOAD_FRAMES, 0.0);

  assert_eq!(posed.description.speed, 0.0);
  assert_eq!(
    posed.description.duration,
    RELOAD_FRAMES as f32 / SkeletonMotionPayload::SAMPLE_FPS
  );
}

#[test]
fn reports_an_empty_motion_as_the_one_frame_it_poses() {
  // The bake reports the single frame it composes, and the duration follows that rather than the count the file
  // declares.
  let posed: VisualMotionPose = bake_held(0, RELOAD_SPEED);

  assert_eq!(posed.description.frame_count, 1);
  assert_eq!(
    posed.description.duration,
    1.0 / (SkeletonMotionPayload::SAMPLE_FPS * played(RELOAD_SPEED))
  );
}

#[test]
fn refuses_a_keyed_motion_that_declares_no_frames() {
  // The bake poses at least one frame whatever the count says, so an empty keyed stream would be indexed at frame
  // zero. The decoder refuses the motion instead of handing back streams no frame can be sampled from.
  let error: String = try_bake(&motion(0, &[keyed_run(0)]), &["wpn_body"], RELOAD_SPEED)
    .expect_err("expect a zero frame keyed motion to be refused")
    .to_string();

  assert!(
    error.contains("declares zero frames but a bone carries rotation keys"),
    "Unexpected error: {error}"
  );
}

#[test]
fn poses_one_frame_for_a_motion_of_nothing_but_held_bones() {
  // A held run costs twenty bytes however many frames the motion declares, so the payload contradicts no count at all
  // and the decode balances. Reserving by the declared count would ask for four billion frames of a pose that never
  // changes; the streams say the motion has one.
  let posed: VisualMotionPose = bake_held(u32::MAX, RELOAD_SPEED);

  assert_eq!(posed.description.frame_count, 1);
  assert_eq!(
    posed.description.duration,
    1.0 / (SkeletonMotionPayload::SAMPLE_FPS * played(RELOAD_SPEED))
  );
  assert_eq!(
    posed.transforms.len(),
    VisualTransform::FLOATS,
    "expect one bone's transform, once"
  );
}

#[test]
fn takes_the_frame_count_from_the_longest_stream_any_bone_carries() {
  // The held bone leads, so taking the first run's length - or the shortest - would collapse a motion that does
  // animate. One keyed bone is enough to make every frame distinct.
  let posed: VisualMotionPose = try_bake(
    &motion(RELOAD_FRAMES, &[held_run(), keyed_run(RELOAD_FRAMES)]),
    &["wpn_body", "wpn_shell"],
    RELOAD_SPEED,
  )
  .expect("expect a two bone motion to bake");

  assert_eq!(posed.description.frame_count, RELOAD_FRAMES);
  assert_eq!(posed.description.bone_count, 2);
  assert_eq!(
    posed.transforms.len(),
    RELOAD_FRAMES as usize * 2 * VisualTransform::FLOATS,
    "expect the buffer to hold every baked frame"
  );
}

#[test]
fn drives_a_bone_its_bank_names_in_another_case() {
  // The engine lower-cases the bank's bone names and the skeleton's before matching them, so `Bip01` drives `bip01`.
  let (skeleton, binds, mut parts) = flat_skeleton(&["bip01"]);

  parts[0].bones[0].name = String::from("Bip01");

  let described: VisualMotionBake = VisualMotionBaker::describe(
    &skeleton,
    &binds,
    &parts,
    &SkeletonMotion {
      definition: definition("idle", 1.0),
      payload: motion(RELOAD_FRAMES, &[keyed_run(RELOAD_FRAMES)]),
    },
  )
  .expect("expect the motion to describe");

  assert_eq!(described.animated_bone_count, 1);
}

#[test]
fn describes_a_motion_as_its_bake_does_without_posing_it() {
  let (skeleton, binds, parts) = flat_skeleton(&["wpn_body", "wpn_hand"]);
  let motion: SkeletonMotion = SkeletonMotion {
    definition: definition("s98b_reload", RELOAD_SPEED),
    payload: motion(RELOAD_FRAMES, &[keyed_run(RELOAD_FRAMES), held_run()]),
  };
  let baked: VisualMotionPose =
    VisualMotionBaker::bake(&skeleton, &binds, &parts, &motion).expect("expect the motion to bake");
  let described: VisualMotionBake =
    VisualMotionBaker::describe(&skeleton, &binds, &parts, &motion).expect("expect the motion to describe");

  assert_eq!(described, baked.description);
}
