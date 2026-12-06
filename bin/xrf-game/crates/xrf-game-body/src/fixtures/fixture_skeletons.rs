use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::{XrfError, XrfResult};
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_visual::AnimatedSkeleton;

use crate::hit_box::skeleton_source::SkeletonSource;

/// Skeletons by visual for a dependent crate's tests, counting every read; a visual it lacks does not read.
#[derive(Default)]
pub struct FixtureSkeletons {
  pub skeletons: BTreeMap<String, Arc<AnimatedSkeleton>>,
  reads: AtomicUsize,
}

impl FixtureSkeletons {
  /// The visual [`Self::of_fixture`] holds its skeleton as.
  pub const VISUAL: &'static str = "actors\\stalker_neutral\\stalker_neutral_1";

  const ZERO: Vector3d = Vector3d { x: 0.0, y: 0.0, z: 0.0 };

  /// Holds [`Self::skeleton`] as [`Self::VISUAL`].
  pub fn of_fixture() -> Self {
    Self {
      skeletons: BTreeMap::from([(String::from(Self::VISUAL), Self::skeleton())]),
      reads: AtomicUsize::new(0),
    }
  }

  /// A root without a shape, a spine with a box 0.4 m across a metre up and one forward of it, and a head above with
  /// a sphere marked not pickable; no motions, so every pose is the binds.
  pub fn skeleton() -> Arc<AnimatedSkeleton> {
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

    Arc::new(AnimatedSkeleton::new(&bones, &records, Vec::new()).expect("expect the records to pair with the bones"))
  }

  /// Returns how many skeletons were asked for, read or not.
  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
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

  /// A bone record bound at `position`, unturned, with a shape of `kind` carrying `flags`.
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
      .ok_or_else(|| XrfError::new_not_found_error(format!("no skeleton for '{visual}'")))
  }
}
