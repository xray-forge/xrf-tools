use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, Affine3d, Cylinder, Sphere, Vector3d};
use xrf_skeleton::{Bone, HitShape, Skeleton};
use xrf_visual::AnimatedSkeleton;

use crate::shell::shell_source::ShellSource;

/// Shells by visual for tests, counting every read: a rigid crate and plank, and a boned barrel. Any other visual fails
/// to read.
#[derive(Default)]
pub struct FixtureShells {
  pub skeletons: BTreeMap<String, Arc<AnimatedSkeleton>>,
  pub bounds: BTreeMap<String, Aabb>,
  reads: AtomicUsize,
}

impl FixtureShells {
  /// Rigid visual of a crate a metre across, standing on its origin.
  pub const CRATE: &'static str = "physics\\box\\box_1m";

  /// Rigid visual of a plank 2 m long along x, 0.2 m wide and 0.4 m tall, standing on its origin.
  pub const PLANK: &'static str = "physics\\plank\\plank_2m";

  /// Boned visual of a barrel standing on its origin.
  ///
  /// The root holds an upright cylinder 0.6 m across and a metre tall, and the lid a sphere that ignores physics. Its
  /// bounds, never read, are a tenth of a metre.
  pub const BARREL: &'static str = "physics\\barrel\\barrel_1";

  /// Creates the source with [`Self::CRATE`], [`Self::PLANK`] and [`Self::BARREL`].
  pub fn of_fixture() -> Self {
    Self {
      skeletons: BTreeMap::from([(String::from(Self::BARREL), Self::barrel())]),
      bounds: BTreeMap::from([
        (
          String::from(Self::CRATE),
          Aabb {
            min: Vector3d::new(-0.5, 0.0, -0.5),
            max: Vector3d::new(0.5, 1.0, 0.5),
          },
        ),
        (
          String::from(Self::PLANK),
          Aabb {
            min: Vector3d::new(-1.0, 0.0, -0.1),
            max: Vector3d::new(1.0, 0.4, 0.1),
          },
        ),
        (
          String::from(Self::BARREL),
          Aabb {
            min: Vector3d::new(-0.05, 0.0, -0.05),
            max: Vector3d::new(0.05, 0.1, 0.05),
          },
        ),
      ]),
      reads: AtomicUsize::new(0),
    }
  }

  /// Returns the number of read attempts, failed ones included, counting skeletons and bounds apart.
  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
  }

  fn barrel() -> Arc<AnimatedSkeleton> {
    let root: Bone = Bone {
      shape: Some(HitShape::Cylinder(Cylinder {
        center: Vector3d::new(0.0, 0.5, 0.0),
        direction: Vector3d::Y,
        height: 1.0,
        radius: 0.3,
      })),
      ..Bone::new("root", None, Affine3d::IDENTITY)
    };
    let lid: Bone = Bone {
      shape: Some(HitShape::Sphere(Sphere {
        center: Vector3d::ZERO,
        radius: 0.2,
      })),
      ignores_physics: true,
      ..Bone::new("lid", Some(0), Affine3d::IDENTITY.with_translation(Vector3d::Y))
    };

    Arc::new(AnimatedSkeleton::new(Skeleton { bones: vec![root, lid] }, Vec::new()))
  }
}

impl ShellSource for FixtureShells {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    self
      .skeletons
      .get(visual)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("no skeleton for '{visual}'")))
  }

  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    self
      .bounds
      .get(visual)
      .copied()
      .ok_or_else(|| XrfError::not_found(format!("no bounds for '{visual}'")))
  }
}
