use xray_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonMotionFlag, SkeletonMotionMark};
use xrf_model_definition::{ClipDefinition, ClipLayer, ClipMark};
use xrf_visual::VisualBone;

use crate::definition::clip_reader::ClipReader;
use crate::definition::model_bones::ModelBones;
use crate::fixtures::BankFixture;

/// Reads the first motion of a bank of two partitions once `change` has set it.
fn read(change: impl FnOnce(&mut SkeletonMotion)) -> ClipDefinition {
  let sources: Vec<VisualBone> = [("bip01_bone_00", None), ("bip01_bone_01", Some(0))]
    .into_iter()
    .map(|(name, parent_index)| VisualBone {
      name: String::from(name),
      parent: String::new(),
      parent_index,
      bind_transform: None,
    })
    .collect();
  let mut bank: SkeletonMotionBank = BankFixture {
    frames: 31,
    ..BankFixture::new(&["walk"])
  }
  .create();

  change(&mut bank.motions[0]);

  ClipReader::new(&ModelBones::new(&sources), &bank.parts).read(&bank.motions[0], "walk")
}

fn assert_near(value: f32, expected: f32) {
  assert!((value - expected).abs() < 1e-5, "expect {expected}, got {value}");
}

#[test]
fn turns_blend_rates_into_seconds_as_the_engine_blends() {
  let clip: ClipDefinition = read(|it| it.definition.falloff = 1.0);

  assert!(clip.is_looped);
  assert!(!read(|it| it.definition.flags = SkeletonMotionFlag::StopAtEnd.mask()).is_looped);
  assert_eq!(clip.mask.as_deref(), Some("legs"));
  assert_near(clip.blend_in, 1.0 / 3.0);
  assert_near(clip.blend_out, 1.0 / 1.5);

  // A cycle never blends out sooner than it blends in.
  assert_near(read(|it| it.definition.falloff = 8.0).blend_out, 1.0 / 3.0);

  let still: ClipDefinition = read(|it| {
    it.definition.accrue = 0.0;
    it.definition.falloff = 0.0;
    it.definition.speed = 0.0;
  });

  assert_eq!((still.blend_in, still.blend_out, still.speed), (0.0, 0.0, 1.0));
}

#[test]
fn makes_an_effect_a_layer_on_its_bone_or_else_on_the_root() {
  let effect = |bone: u16| {
    read(|it| {
      it.definition.flags = SkeletonMotionFlag::Fx.mask() | SkeletonMotionFlag::StopAtEnd.mask();
      it.definition.bone_or_part = bone;
      it.definition.power = 0.5;
      it.definition.falloff = 8.0;
    })
  };
  let layer = |bone: &str| {
    Some(ClipLayer {
      bone: String::from(bone),
      weight: 0.5,
    })
  };

  assert_eq!(effect(1).layer, layer("bip01_bone_01"));
  assert_eq!(effect(u16::MAX).layer, layer("bip01_bone_00"));
  assert_eq!(effect(1).mask, None);
  assert!(effect(1).is_looped);
  assert_near(effect(1).blend_out, 1.0 / 12.0);

  let fast = |flags: u32| {
    read(|it| {
      it.definition.flags = flags;
      it.definition.speed = 2.0;
    })
  };

  // The engine blends an effect faster when it plays faster, and a cycle not.
  assert_near(fast(SkeletonMotionFlag::Fx.mask()).blend_in, 1.0 / 6.0);
  assert_near(fast(0).blend_in, 1.0 / 3.0);
}

#[test]
fn places_marks_within_the_clip_and_keeps_one_that_never_happens() {
  let mark = |name: &str, intervals: &[(f32, f32)]| SkeletonMotionMark {
    name: String::from(name),
    terminator: String::from("\n"),
    intervals: intervals.to_vec(),
  };
  let clip: ClipDefinition = read(|it| {
    it.definition.marks = vec![
      mark("Left foot", &[(-0.0003, 0.25), (0.5, 1.03)]),
      mark("Right foot", &[]),
    ];
  });
  let expect = |name: &str, interval: Option<[f32; 2]>| ClipMark {
    name: String::from(name),
    interval,
  };

  assert_eq!(
    clip.marks,
    [
      expect("Left foot", Some([0.0, 0.25])),
      expect("Left foot", Some([0.5, 1.0])),
      expect("Right foot", None),
    ]
  );
}
