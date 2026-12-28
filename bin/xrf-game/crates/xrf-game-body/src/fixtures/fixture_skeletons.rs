use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xray_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xray_skeleton::{
  SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit, SkeletonMotion, SkeletonMotionBank,
  SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonMotionMark, SkeletonMotionPayload,
};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_visual::{AnimatedSkeleton, AnimationLibrary};

use crate::model::skeleton_source::SkeletonSource;

/// Skeletons by visual for the tests of dependent crates. It counts every read, and a visual it lacks cannot be read.
#[derive(Default)]
pub struct FixtureSkeletons {
  pub skeletons: BTreeMap<String, Arc<AnimatedSkeleton>>,
  reads: AtomicUsize,
}

impl FixtureSkeletons {
  /// Visual under which [`Self::of_fixture`] stores its skeleton.
  pub const VISUAL: &'static str = "actors\\stalker_neutral\\stalker_neutral_1";

  const ZERO: Vector3d = Vector3d { x: 0.0, y: 0.0, z: 0.0 };

  /// Creates a set with [`Self::skeleton`] as [`Self::VISUAL`].
  pub fn of_fixture() -> Self {
    Self {
      skeletons: BTreeMap::from([(String::from(Self::VISUAL), Self::skeleton())]),
      reads: AtomicUsize::new(0),
    }
  }

  /// Creates a set with a skeleton of two motions as [`Self::VISUAL`], for the timing of first-person hands. Neither
  /// motion moves a bone.
  ///
  /// `Hand_Draw`, named with capitals, has 30 frames at twice the rate and holds its end. Its `draw` mark is open from
  /// 0.2 to 0.3 and from 0.4 to 0.45 seconds. `hand_idle` is a loop of 60 frames at its own rate without marks.
  pub fn of_hands() -> Self {
    let draw: SkeletonMotion = SkeletonMotion {
      definition: SkeletonMotionDefinition {
        flags: SkeletonMotionFlag::StopAtEnd.mask(),
        speed: 2.0,
        marks: vec![SkeletonMotionMark {
          name: String::from("draw"),
          terminator: String::from("\n"),
          intervals: vec![(0.2, 0.3), (0.4, 0.45)],
        }],
        ..Self::definition("Hand_Draw")
      },
      payload: Self::payload("Hand_Draw", 30),
    };
    let idle: SkeletonMotion = SkeletonMotion {
      definition: Self::definition("hand_idle"),
      payload: Self::payload("hand_idle", 60),
    };
    let library: AnimationLibrary = AnimationLibrary::new(SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts: Vec::new(),
      motions: vec![draw, idle],
    });

    Self {
      skeletons: BTreeMap::from([(String::from(Self::VISUAL), Self::create(vec![Arc::new(library)]))]),
      reads: AtomicUsize::new(0),
    }
  }

  /// Creates a skeleton without motions, so every pose is the bind pose.
  ///
  /// It has a root without a shape, a spine a metre up with a box 0.4 m across a metre ahead of it, and a head above
  /// with a sphere marked not pickable.
  pub fn skeleton() -> Arc<AnimatedSkeleton> {
    Self::create(Vec::new())
  }

  /// Creates the bones of [`Self::skeleton`] with the motions of `libraries`.
  fn create(libraries: Vec<Arc<AnimationLibrary>>) -> Arc<AnimatedSkeleton> {
    let bones: Vec<OgfBone> = vec![
      Self::bone("root", ""),
      Self::bone("spine", "root"),
      Self::bone("head", "spine"),
    ];
    let records: Vec<OgfBoneIkData> = vec![
      Self::record(Self::ZERO, (SkeletonBoneShapeKind::None, 0), "bone"),
      Self::record(Vector3d::new(0.0, 1.0, 1.0), (SkeletonBoneShapeKind::Box, 0), "flesh"),
      Self::record(
        Vector3d::new(0.0, 0.5, 0.0),
        (SkeletonBoneShapeKind::Sphere, SkeletonBoneShape::NO_PICKABLE_FLAG),
        "head",
      ),
    ];

    Arc::new(AnimatedSkeleton::new(&bones, &records, libraries).expect("expect the records to pair with the bones"))
  }

  /// Returns the number of skeletons requested, readable or not.
  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
  }

  /// Creates a looping motion named `name` at its own rate, on every partition and without marks.
  fn definition(name: &str) -> SkeletonMotionDefinition {
    SkeletonMotionDefinition {
      name: String::from(name),
      flags: 0,
      bone_or_part: u16::MAX,
      motion: 0,
      speed: 1.0,
      power: 1.0,
      accrue: 2.0,
      falloff: 2.0,
      marks: Vec::new(),
    }
  }

  /// Creates a payload of `frames` frames without keys for any bone.
  fn payload(name: &str, frames: u32) -> SkeletonMotionPayload {
    SkeletonMotionPayload {
      label: String::from(name),
      count: frames,
      keys: Vec::new(),
    }
  }

  fn bone(name: &str, parent: &str) -> OgfBone {
    OgfBone {
      name: String::from(name),
      parent: String::from(parent),
      obb: Obb {
        rotation: [Self::ZERO; 3],
        center: Self::ZERO,
        half_extents: Self::ZERO,
      },
    }
  }

  /// Creates a bone record bound at `position` without rotation, with a shape of `kind` and `flags`.
  fn record(position: Vector3d, (kind, flags): (SkeletonBoneShapeKind, u16), material: &str) -> OgfBoneIkData {
    OgfBoneIkData {
      version: 1,
      game_material: String::from(material),
      shape: SkeletonBoneShape {
        kind,
        flags,
        obb: Obb {
          rotation: [
            Vector3d::new(1.0, 0.0, 0.0),
            Vector3d::new(0.0, 1.0, 0.0),
            Vector3d::new(0.0, 0.0, 1.0),
          ],
          center: Self::ZERO,
          half_extents: Vector3d::new(0.2, 0.2, 0.2),
        },
        sphere: Sphere {
          center: Self::ZERO,
          radius: 0.1,
        },
        cylinder: Cylinder {
          center: Self::ZERO,
          direction: Self::ZERO,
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
      bind_rotation: Self::ZERO,
      bind_position: position,
      mass: 0.0,
      center_of_mass: Self::ZERO,
    }
  }
}

impl SkeletonSource for FixtureSkeletons {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    self
      .skeletons
      .get(visual)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("no skeleton for '{visual}'")))
  }
}
