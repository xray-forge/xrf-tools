//! Motions of a bank read as clips.

use xray_skeleton::fixtures::SkeletonMotionFixture;
use xray_skeleton::{
  SkeletonBoneMotion, SkeletonMotionBank, SkeletonMotionFlag, SkeletonMotionMark, SkeletonPart, SkeletonPartBone,
};
use xrf_skeleton::{ClipMark, ClipSet, ClipTrack};

use crate::xray_clip_import::XrayClipImport;

const MOTIONS: SkeletonMotionFixture = SkeletonMotionFixture { bones: 3, frames: 4 };

fn bank() -> SkeletonMotionBank {
  MOTIONS.render_bank([String::from("Walk"), String::from("die")])
}

fn part(name: &str, bones: &[(&str, u32)]) -> SkeletonPart {
  SkeletonPart {
    name: String::from(name),
    bones: bones
      .iter()
      .map(|(name, run)| SkeletonPartBone {
        name: String::from(*name),
        run: *run,
      })
      .collect(),
  }
}

#[test]
fn names_the_bone_of_each_track_by_its_run_and_not_by_the_order_of_the_partitions() {
  let mut bank: SkeletonMotionBank = bank();

  bank.parts = vec![
    part("legs", &[("foot", 2)]),
    part("torso", &[("spine", 0), ("head", 1)]),
  ];

  let set: ClipSet = XrayClipImport::read_bank(bank);

  assert_eq!(set.bones, ["spine", "head", "foot"]);
  assert_eq!(set.masks[1].name, "torso");
  assert_eq!(set.masks[1].bones, ["spine", "head"]);
}

#[test]
fn gives_a_run_to_the_last_bone_listed_for_it_as_the_engine_does() {
  let mut bank: SkeletonMotionBank = bank();

  bank.parts = vec![part("body", &[("spine", 0), ("head", 1), ("neck", 1), ("foot", 7)])];

  assert_eq!(XrayClipImport::read_bank(bank).bones[..2], ["spine", "neck"]);
}

#[test]
fn reads_how_a_motion_plays_as_the_engine_keeps_it() {
  let mut bank: SkeletonMotionBank = bank();
  let definition = &mut bank.motions[1].definition;

  definition.flags = SkeletonMotionFlag::StopAtEnd.mask();
  definition.bone_or_part = u16::MAX;
  definition.speed = 0.0;
  definition.accrue = 2.0;
  definition.falloff = 2.0;
  definition.marks = vec![
    SkeletonMotionMark {
      name: String::from("Left"),
      terminator: String::from("\n"),
      intervals: vec![(0.1, 0.2), (0.3, 0.4)],
    },
    // A mark without an interval never happens.
    SkeletonMotionMark {
      name: String::from("Right"),
      terminator: String::from("\n"),
      intervals: Vec::new(),
    },
  ];

  let set: ClipSet = XrayClipImport::read_bank(bank);
  let mark = |start: f32, end: f32| ClipMark {
    name: String::from("Left"),
    start,
    end,
  };

  assert_eq!(set.clips[0].name, "Walk");
  assert!(set.clips[0].is_looped);
  assert_eq!(set.clips[0].mask, Some(0));
  assert_eq!((set.clips[1].frame_rate, set.clips[1].frame_count), (30.0, 4));
  assert_eq!(set.clips[1].speed, 1.0, "a motion that would never advance");
  // The engine floors a rate to steps of 1/655.35 and keeps the falloff at least a step below the accrue.
  assert!((set.clips[1].blend_in_rate - 1.5 * 1310.0 / 655.35).abs() < 1e-5);
  assert!((set.clips[1].blend_out_rate - 1.5 * 1309.0 / 655.35).abs() < 1e-5);
  assert!(!set.clips[1].is_looped);
  assert_eq!(set.clips[1].mask, None);
  assert_eq!(set.clips[1].marks, [mark(0.1, 0.2), mark(0.3, 0.4)]);
}

#[test]
fn decodes_the_keys_of_the_clip_asked_for_and_refuses_ones_that_do_not_fit_the_bones() {
  let mut bank: SkeletonMotionBank = bank();
  let runs: Vec<SkeletonBoneMotion> = bank.motions[0].payload.decode_bone_motions(3).expect("the runs");

  bank.motions[1].payload.keys.pop();

  let set: ClipSet = XrayClipImport::read_bank(bank);
  let tracks: Vec<ClipTrack> = set.tracks.read_tracks(0).expect("the tracks");

  assert_eq!(tracks.len(), 3);
  assert_eq!(tracks[0].rotations, runs[0].rotations);
  assert_eq!(tracks[0].translations, runs[0].translations);
  assert!(tracks[0].scales.is_empty());
  assert!(set.tracks.read_tracks(1).is_err());
}
