//! What posing a skeleton costs a frame, over a skeleton and motion made here.
//!
//! The skeleton is a stalker's 45 bones in a tree. Its motion of 80 frames mixes key runs as the shipped banks do:
//! rotations streaming over a held offset, both held, and streamed 8 and 16 bit translations. These are the same keys
//! `xrf-skeleton`'s motions bench decodes.

use std::hint::black_box;
use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xrf_skeleton::{
  SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit, SkeletonMotion, SkeletonMotionBank,
  SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
};
use xrf_visual::{AnimatedSkeleton, AnimationClip, AnimationLibrary};

/// Bones of the skeleton, a stalker's.
const BONES: usize = 45;

/// Frames of the motion, about the shipped banks' mean (77).
const FRAMES: u32 = 80;

const MOTION: &str = "norm_walk_fwd_0";

/// A run's flags, as `SkeletonMotions.hpp` names them.
const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

fn vector(x: f32, y: f32, z: f32) -> Vector3d {
  Vector3d { x, y, z }
}

fn empty_obb() -> Obb {
  Obb {
    rotation: [vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0)],
    center: vector(0.0, 0.0, 0.0),
    half_extents: vector(0.0, 0.0, 0.0),
  }
}

fn bone_name(bone: usize) -> String {
  format!("bip01_bone_{bone:02}")
}

/// Bone `bone`, a child of the bone halfway up the tree.
fn bone(bone: usize) -> OgfBone {
  OgfBone {
    name: bone_name(bone),
    parent: if bone == 0 {
      String::new()
    } else {
      bone_name((bone - 1) / 2)
    },
    obb: empty_obb(),
  }
}

/// A bind record carrying nothing but the transform a pose is composed from.
fn bind(bone: usize) -> OgfBoneIkData {
  OgfBoneIkData {
    version: 1,
    game_material: String::from("default"),
    shape: SkeletonBoneShape {
      kind: SkeletonBoneShapeKind::None,
      flags: 0,
      obb: empty_obb(),
      sphere: Sphere {
        center: vector(0.0, 0.0, 0.0),
        radius: 0.0,
      },
      cylinder: Cylinder {
        center: vector(0.0, 0.0, 0.0),
        direction: vector(0.0, 0.0, 0.0),
        height: 0.0,
        radius: 0.0,
      },
    },
    joint: OgfJointIkData {
      kind: SkeletonJointKind::None,
      limits: core::array::from_fn(|_| SkeletonJointLimit {
        min: 0.0,
        max: 0.0,
        spring_factor: 0.0,
        damping_factor: 0.0,
      }),
      spring_factor: 0.0,
      damping_factor: 0.0,
      ik_flags: 0,
      break_force: 0.0,
      break_torque: 0.0,
      friction: Some(0.0),
    },
    bind_rotation: vector(0.1 * bone as f32, 0.0, 0.0),
    bind_position: vector(0.0, 0.1, 0.0),
    mass: 0.0,
    center_of_mass: vector(0.0, 0.0, 0.0),
  }
}

/// The flags of bone `bone`'s run, mixed as the shipped banks mix them: of 20 runs, nine stream rotations over a held
/// offset, nine hold both, one streams 8 bit translations and one 16 bit ones.
fn flags(bone: usize) -> u8 {
  match bone % 20 {
    0..9 => 0,
    9..18 => ROTATION_KEYS_ABSENT,
    18 => TRANSLATION_KEYS_PRESENT,
    _ => TRANSLATION_KEYS_PRESENT | TRANSLATION_KEYS_16_BIT,
  }
}

/// The keys of every bone's run, wandering as a recorded motion's do.
fn keys() -> Vec<u8> {
  let mut keys: Vec<u8> = Vec::new();

  for bone in 0..BONES {
    let flags: u8 = flags(bone);
    let wander =
      |frame: u32, component: usize| ((frame as f32 * 0.21 + (bone + component) as f32).sin() * 30000.0) as i16;

    keys.push(flags);

    if flags & ROTATION_KEYS_ABSENT != 0 {
      (0..4).for_each(|component| keys.extend_from_slice(&wander(0, component).to_le_bytes()));
    } else {
      keys.extend_from_slice(&0xDEAD_BEEF_u32.to_le_bytes());

      for frame in 0..FRAMES {
        (0..4).for_each(|component| keys.extend_from_slice(&wander(frame, component).to_le_bytes()));
      }
    }

    if flags & TRANSLATION_KEYS_PRESENT != 0 {
      keys.extend_from_slice(&0xFEED_FACE_u32.to_le_bytes());

      for frame in 0..FRAMES {
        for component in 0..3 {
          match flags & TRANSLATION_KEYS_16_BIT != 0 {
            true => keys.extend_from_slice(&wander(frame, component).to_le_bytes()),
            false => keys.push((wander(frame, component) >> 8) as u8),
          }
        }
      }

      // The scale the keys multiply, then the offset they start from.
      [0.001_f32, 0.002, 0.001]
        .iter()
        .for_each(|value| keys.extend_from_slice(&value.to_le_bytes()));
    }

    [0.0_f32, 0.1, 0.0]
      .iter()
      .for_each(|value| keys.extend_from_slice(&value.to_le_bytes()));
  }

  keys
}

/// A library of one partition holding every bone, and one motion played on it.
fn library() -> AnimationLibrary {
  AnimationLibrary::new(SkeletonMotionBank {
    version: SkeletonMotionBank::MAXIMUM_VERSION,
    parts: vec![SkeletonPart {
      name: String::from("default"),
      bones: (0..BONES)
        .map(|bone| SkeletonPartBone {
          name: bone_name(bone),
          run: bone as u32,
        })
        .collect(),
    }],
    motions: vec![SkeletonMotion {
      definition: SkeletonMotionDefinition {
        name: String::from(MOTION),
        flags: 0,
        bone_or_part: 0,
        motion: 0,
        speed: 1.0,
        power: 1.0,
        accrue: 2.0,
        falloff: 2.0,
        marks: Vec::new(),
      },
      payload: SkeletonMotionPayload {
        label: String::from(MOTION),
        count: FRAMES,
        keys: keys(),
      },
    }],
  })
}

fn bench_animation(criterion: &mut Criterion) {
  let bones: Vec<OgfBone> = (0..BONES).map(bone).collect();
  let binds: Vec<OgfBoneIkData> = (0..BONES).map(bind).collect();
  let skeleton: AnimatedSkeleton =
    AnimatedSkeleton::new(&bones, &binds, vec![Arc::new(library())]).expect("binds pairing with bones");
  let clip: AnimationClip = skeleton.find_clip(MOTION).expect("a decodable motion");
  let pose: Vec<f32> = skeleton.pose_clip(&clip, 0.5);

  assert_eq!(pose.len() % BONES, 0, "a transform a bone");
  assert_ne!(pose, skeleton.pose_clip(&clip, 1.0), "the motion to move its bones");

  let mut group = criterion.benchmark_group("animation");
  let mut time: f32 = 0.0;

  group.throughput(Throughput::Elements(BONES as u64));
  group.bench_function("find_clip", |bencher| {
    bencher.iter(|| black_box(skeleton.find_clip(black_box(MOTION))));
  });
  group.bench_function("pose_clip", |bencher| {
    bencher.iter(|| {
      time = (time + 0.033) % 2.5;
      black_box(skeleton.pose_clip(black_box(&clip), time))
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_animation
}
criterion_main!(benches);
