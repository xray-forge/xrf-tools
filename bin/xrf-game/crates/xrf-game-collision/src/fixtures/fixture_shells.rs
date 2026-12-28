use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xray_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, Cylinder, Obb, Sphere, Vector3d};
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
  /// The root holds an upright cylinder 0.6 m across and a metre tall, and the lid a sphere marked `sfNoPhysics`. Its
  /// bounds, never read, are a tenth of a metre.
  pub const BARREL: &'static str = "physics\\barrel\\barrel_1";

  const ZERO: Vector3d = Vector3d { x: 0.0, y: 0.0, z: 0.0 };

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
    let bones: Vec<OgfBone> = vec![Self::bone("root", ""), Self::bone("lid", "root")];
    let mut body: SkeletonBoneShape = Self::shape(SkeletonBoneShapeKind::Cylinder, 0);
    let mut lid: SkeletonBoneShape = Self::shape(SkeletonBoneShapeKind::Sphere, SkeletonBoneShape::NO_PHYSICS_FLAG);

    body.cylinder = Cylinder {
      center: Vector3d::new(0.0, 0.5, 0.0),
      direction: Vector3d::new(0.0, 1.0, 0.0),
      height: 1.0,
      radius: 0.3,
    };
    lid.sphere.radius = 0.2;

    let records: Vec<OgfBoneIkData> = vec![
      Self::record(Self::ZERO, body),
      Self::record(Vector3d::new(0.0, 1.0, 0.0), lid),
    ];

    Arc::new(AnimatedSkeleton::new(&bones, &records, Vec::new()).expect("expect the records to pair with the bones"))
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

  fn shape(kind: SkeletonBoneShapeKind, flags: u16) -> SkeletonBoneShape {
    SkeletonBoneShape {
      kind,
      flags,
      obb: Obb {
        rotation: [
          Vector3d::new(1.0, 0.0, 0.0),
          Vector3d::new(0.0, 1.0, 0.0),
          Vector3d::new(0.0, 0.0, 1.0),
        ],
        center: Self::ZERO,
        half_extents: Self::ZERO,
      },
      sphere: Sphere {
        center: Self::ZERO,
        radius: 0.0,
      },
      cylinder: Cylinder {
        center: Self::ZERO,
        direction: Self::ZERO,
        height: 0.0,
        radius: 0.0,
      },
    }
  }

  /// Creates a bone record bound at `position`, unturned, with `shape`.
  fn record(position: Vector3d, shape: SkeletonBoneShape) -> OgfBoneIkData {
    OgfBoneIkData {
      version: 1,
      game_material: String::from("objects\\barrel"),
      shape,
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
