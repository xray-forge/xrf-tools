use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Affine3d, Obb, Sphere, Vector3d};
use xrf_skeleton::{Bone, BoneJoint, Clip, ClipMark, ClipSet, HitShape, Skeleton};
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
    let mark = |start: f32, end: f32| ClipMark {
      name: String::from("draw"),
      start,
      end,
    };
    let draw: Clip = Clip {
      speed: 2.0,
      is_looped: false,
      marks: vec![mark(0.2, 0.3), mark(0.4, 0.45)],
      ..Self::clip("Hand_Draw", 30)
    };
    let library: AnimationLibrary = AnimationLibrary::new(ClipSet {
      clips: vec![draw, Self::clip("hand_idle", 60)],
      masks: Vec::new(),
      bones: Vec::new(),
      tracks: Box::new(vec![Vec::new(); 2]),
    });

    Self {
      skeletons: BTreeMap::from([(String::from(Self::VISUAL), Self::create(vec![Arc::new(library)]))]),
      reads: AtomicUsize::new(0),
    }
  }

  /// Creates a skeleton without motions, so every pose is the bind pose.
  ///
  /// It has a root without a shape, a spine a metre up with a box 0.4 m across a metre ahead of it, and a head above
  /// with a sphere that ignores rays. No bone turns against its parent.
  pub fn skeleton() -> Arc<AnimatedSkeleton> {
    Self::create(Vec::new())
  }

  /// Creates the bones of [`Self::skeleton`] with the motions of `libraries`.
  fn create(libraries: Vec<Arc<AnimationLibrary>>) -> Arc<AnimatedSkeleton> {
    let place = |y: f32, z: f32| Affine3d::IDENTITY.with_translation(Vector3d::new(0.0, y, z));
    let joint: Option<BoneJoint> = Some(BoneJoint::default());

    Arc::new(AnimatedSkeleton::new(
      Skeleton {
        bones: vec![
          Bone {
            surface: String::from("bone"),
            joint: joint.clone(),
            ..Bone::new("root", None, Affine3d::IDENTITY)
          },
          Bone {
            surface: String::from("flesh"),
            shape: Some(HitShape::Box(Obb {
              rotation: [Vector3d::X, Vector3d::Y, Vector3d::Z],
              center: Vector3d::ZERO,
              half_extents: Vector3d::new(0.2, 0.2, 0.2),
            })),
            joint: joint.clone(),
            ..Bone::new("spine", Some(0), place(1.0, 1.0))
          },
          Bone {
            surface: String::from("head"),
            shape: Some(HitShape::Sphere(Sphere {
              center: Vector3d::ZERO,
              radius: 0.1,
            })),
            ignores_rays: true,
            joint,
            ..Bone::new("head", Some(1), place(0.5, 0.0))
          },
        ],
      },
      libraries,
    ))
  }

  /// Returns the number of skeletons requested, readable or not.
  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
  }

  /// Creates a looping motion of `frames` frames at its own rate, on every partition and without marks.
  fn clip(name: &str, frames: u32) -> Clip {
    Clip {
      name: String::from(name),
      frame_rate: 30.0,
      frame_count: frames,
      speed: 1.0,
      blend_in_rate: 3.0,
      blend_out_rate: 3.0,
      is_looped: true,
      mask: None,
      marks: Vec::new(),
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
