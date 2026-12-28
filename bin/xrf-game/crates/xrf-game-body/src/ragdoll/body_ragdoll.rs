use std::fmt::{self, Debug, Formatter};
use std::iter;

use xray_skeleton::SkeletonJointKind;
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::{JointRange, ObstaclePart, ObstaclePlace, RagdollPart, RagdollShape, RigidBodyState};
use xrf_visual::AnimatedSkeleton;

use crate::pose::pose_sampler::PoseSampler;
use crate::ragdoll::body_fit::BodyFit;

/// Ragdoll of a visual's skeleton, X-Ray's `CPhysicsShell`, built from its bone records.
///
/// Each bone with a joint to another is a rigid part, which also holds the bones welded to it. The type also gives the
/// place of every bone for the places of the parts.
pub struct BodyRagdoll {
  shape: RagdollShape,
  /// Main bone of each part.
  bones: Vec<usize>,
  /// Part of each bone.
  bone_parts: Vec<usize>,
  /// Parent of each bone.
  bone_parents: Vec<Option<usize>>,
  /// Every bone, each after its parent.
  order: Vec<usize>,
}

impl BodyRagdoll {
  /// Least half size of a piece, in metres. A thinner limb would slip between the contacts of a step.
  const LEAST_HALF: f32 = 0.02;

  /// Radius of the ball for a part whose bones have no shape, in metres.
  const SHAPELESS_RADIUS: f32 = 0.05;

  /// Least mass of a part, in kilograms. A joint between bodies of very different mass does not hold.
  const LEAST_MASS: f32 = 0.5;

  /// Distance along a part's axes that counts in the fit of a pose, in metres.
  const FIT_ARM: f32 = 0.1;

  /// Creates the ragdoll of `skeleton`. A bone welded to its parent (`jtRigid`) or without a shape belongs to its
  /// parent's part, and any other bone is a part.
  ///
  /// # Errors
  ///
  /// Returns an error for a skeleton without bones, or one that the physics refuses.
  pub fn new(skeleton: &AnimatedSkeleton) -> XrfResult<Self> {
    let binds: Vec<Mat4> = PoseSampler::default().sample(skeleton);
    let mut bones: Vec<usize> = Vec::new();
    let mut parents: Vec<Option<usize>> = Vec::new();
    let mut bone_parts: Vec<usize> = vec![0; skeleton.count_bones()];

    let mut is_root_solid: bool = false;
    let order: Vec<usize> = Self::list_from_root(skeleton);

    for &bone in &order {
      let record = &skeleton.get_records()[bone];
      let is_solid: bool = ObstaclePart::of_bone(&record.shape, &Mat4::IDENTITY).is_some();
      let parent: Option<usize> = skeleton.get_parent(bone).map(|parent| bone_parts[parent]);

      if bones.is_empty() {
        parents.push(None);
        bones.push(bone);
        is_root_solid = is_solid;
      } else if is_solid && parent == Some(0) && !is_root_solid {
        // Motions move a root without a shape apart from the body, so its part takes the place of its first solid bone.
        bones[0] = bone;
        is_root_solid = true;
      } else if is_solid && parent.is_some() && record.joint.kind != SkeletonJointKind::Rigid {
        bone_parts[bone] = bones.len();
        parents.push(parent);
        bones.push(bone);
      } else {
        bone_parts[bone] = parent.unwrap_or_default();
      }
    }

    if bones.is_empty() {
      return Err(XrfError::invalid("A skeleton without bones has no body to fall"));
    }

    let parts: Vec<RagdollPart> = iter::zip(&bones, parents)
      .enumerate()
      .map(|(part, (&bone, parent))| {
        let own: Vec<usize> = (0..bone_parts.len()).filter(|&it| bone_parts[it] == part).collect();

        RagdollPart {
          parent,
          pieces: Self::create_pieces(skeleton, &binds, bone, &own),
          place: Self::find_place(&binds[bone]),
          mass: own
            .iter()
            .map(|&bone| skeleton.get_records()[bone].mass)
            .sum::<f32>()
            .max(Self::LEAST_MASS),
          // A visual stores each range negated, with its ends swapped.
          ranges: skeleton.get_records()[bone]
            .joint
            .limits
            .each_ref()
            .map(|limit| JointRange {
              min: -limit.max,
              max: -limit.min,
            }),
          twist: Self::find_twist(skeleton, &binds, bone),
        }
      })
      .collect();

    Ok(Self {
      shape: RagdollShape::new(&parts)?,
      bones,
      bone_parts,
      bone_parents: (0..skeleton.count_bones())
        .map(|bone| skeleton.get_parent(bone))
        .collect(),
      order,
    })
  }

  /// Returns the jointed shape for the physics.
  pub fn get_shape(&self) -> &RagdollShape {
    &self.shape
  }

  /// Returns the part of skeleton bone `bone`, or the root's part past the last bone.
  pub fn get_part(&self, bone: usize) -> usize {
    self.bone_parts.get(bone).copied().unwrap_or_default()
  }

  /// Returns the place of each part for a body with its bones posed as `bones`.
  pub fn find_places(&self, bones: &[Mat4]) -> Vec<ObstaclePlace> {
    self.bones.iter().map(|&bone| Self::find_place(&bones[bone])).collect()
  }

  /// Returns the transform of every bone for a body whose parts lie as `parts`, by bone index.
  ///
  /// The main bone of each part follows the part. The other bones keep their place on it from the pose `held`, as
  /// fingers stay closed on what they held. Parts of another ragdoll, such as from a save made before the visual
  /// changed, give `held` itself.
  pub fn pose(&self, parts: &[RigidBodyState], held: &[Mat4]) -> Vec<Mat4> {
    if parts.len() != self.bones.len() {
      return held.to_vec();
    }

    let moves: Vec<Mat4> = iter::zip(parts, &self.bones)
      .map(|(part, &bone)| Mat4::from_rotation_translation(part.rotation, part.position) * held[bone].inverse())
      .collect();

    iter::zip(held, &self.bone_parts)
      .map(|(bone, &part)| moves[part] * *bone)
      .collect()
  }

  /// Returns the placement at which the pose `bones` covers the body lying as `parts` best. `bones` stand at the origin
  /// and face `+z`. The mass centres coincide, and the rotation about them brings the parts nearest.
  pub fn fit(&self, bones: &[Mat4], parts: &[RigidBodyState]) -> BodyFit {
    let stood: Vec<ObstaclePlace> = self.find_places(bones);
    let from: Vec3 = self.shape.find_center(stood.iter().copied());
    let to: Vec3 = self.find_center(parts);
    // The rotation weighs the place of each part by its distance from the centre, and points [`Self::FIT_ARM`] along
    // each part's axes. Only the axes show a rotation where the parts stand over one another.
    let (sin, cos): (f32, f32) = iter::zip(&stood, parts)
      .flat_map(|(stood, part)| {
        [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z].map(|axis| {
          if axis == Vec3::ZERO {
            (stood.position - from, part.position - to)
          } else {
            (
              stood.rotation * axis * Self::FIT_ARM,
              part.rotation * axis * Self::FIT_ARM,
            )
          }
        })
      })
      .fold((0.0, 0.0), |(sin, cos), (stood, part)| {
        (
          sin + stood.z * part.x - stood.x * part.z,
          cos + stood.x * part.x + stood.z * part.z,
        )
      });
    let yaw: f32 = sin.atan2(cos);
    let turn: Quat = Quat::from_rotation_y(yaw);
    let apart: f32 = iter::zip(&stood, parts)
      .map(|(stood, part)| (turn * stood.rotation).angle_between(part.rotation))
      .sum();

    BodyFit {
      position: (to - turn * from).with_y(0.0),
      yaw,
      apart: apart / parts.len().max(1) as f32,
    }
  }

  /// Returns the transform of every bone at `weight` of the way from the pose `from` to `to`.
  ///
  /// Each bone rotates on its parent while the whole body moves by its mass centre, so a body that gets up neither
  /// stretches nor leaves the ground.
  pub fn blend(&self, from: &[Mat4], to: &[Mat4], weight: f32) -> Vec<Mat4> {
    let mut bones: Vec<Mat4> = vec![Mat4::IDENTITY; from.len()];

    for &bone in &self.order {
      let parent: Option<usize> = self.bone_parents[bone];
      let local =
        |pose: &[Mat4]| Self::find_place(&parent.map_or(pose[bone], |parent| pose[parent].inverse() * pose[bone]));
      let (from, to): (ObstaclePlace, ObstaclePlace) = (local(from), local(to));
      let turned: Mat4 = Mat4::from_rotation_translation(
        from.rotation.slerp(to.rotation, weight),
        from.position.lerp(to.position, weight),
      );

      bones[bone] = parent.map_or(turned, |parent| bones[parent] * turned);
    }

    let center = |bones: &[Mat4]| self.shape.find_center(self.find_places(bones));
    let shift: Vec3 = center(from).lerp(center(to), weight) - center(&bones);

    for bone in &mut bones {
      bone.w_axis += shift.extend(0.0);
    }

    bones
  }

  /// Returns the mass centre of a body lying as `parts`.
  pub fn find_center(&self, parts: &[RigidBodyState]) -> Vec3 {
    self.shape.find_center(parts.iter().map(RigidBodyState::get_place))
  }

  /// Returns every bone of `skeleton`, each after its parent.
  fn list_from_root(skeleton: &AnimatedSkeleton) -> Vec<usize> {
    let mut bones: Vec<usize> = (0..skeleton.count_bones())
      .filter(|&bone| skeleton.get_parent(bone).is_none())
      .collect();
    let mut next: usize = 0;

    while let Some(&parent) = bones.get(next) {
      bones.extend((0..skeleton.count_bones()).filter(|&bone| skeleton.get_parent(bone) == Some(parent)));
      next += 1;
    }

    bones
  }

  /// Creates the pieces of the part with main bone `bone` and the bones `own`, in the part's own space.
  fn create_pieces(skeleton: &AnimatedSkeleton, binds: &[Mat4], bone: usize, own: &[usize]) -> Vec<ObstaclePart> {
    let from: Mat4 = binds[bone].inverse();
    let pieces: Vec<ObstaclePart> = own
      .iter()
      .filter_map(|&bone| ObstaclePart::of_bone(&skeleton.get_records()[bone].shape, &(from * binds[bone])))
      .map(Self::round)
      .collect();

    if pieces.is_empty() {
      vec![ObstaclePart::Sphere {
        center: Vec3::ZERO,
        radius: Self::SHAPELESS_RADIUS,
      }]
    } else {
      pieces
    }
  }

  /// Returns `piece` as a limb, no thinner than [`Self::LEAST_HALF`]. A piece longer than wide gets round ends, on
  /// which it rolls instead of standing.
  fn round(piece: ObstaclePart) -> ObstaclePart {
    match piece {
      ObstaclePart::Box {
        center,
        rotation,
        half_extents,
      } => ObstaclePart::Box {
        center,
        rotation,
        half_extents: half_extents.max(Vec3::splat(Self::LEAST_HALF)),
      },
      ObstaclePart::Sphere { center, radius } => ObstaclePart::Sphere {
        center,
        radius: radius.max(Self::LEAST_HALF),
      },
      ObstaclePart::Cylinder {
        center,
        rotation,
        half_height,
        radius,
      } => {
        let radius: f32 = radius.max(Self::LEAST_HALF);

        if half_height > radius {
          ObstaclePart::Capsule {
            center,
            rotation,
            half_height: half_height - radius,
            radius,
          }
        } else {
          ObstaclePart::Cylinder {
            center,
            rotation,
            half_height: half_height.max(Self::LEAST_HALF),
            radius,
          }
        }
      }
      ObstaclePart::Capsule { .. } => piece,
    }
  }

  /// Returns the own axis along which `bone` lies, the one nearest to its first child bone. The last bone of a limb
  /// uses X.
  fn find_twist(skeleton: &AnimatedSkeleton, binds: &[Mat4], bone: usize) -> usize {
    (0..skeleton.count_bones())
      .find(|&child| skeleton.get_parent(child) == Some(bone))
      .map_or(0, |child| {
        (binds[bone].inverse() * binds[child])
          .w_axis
          .truncate()
          .abs()
          .max_position()
      })
  }

  fn find_place(bone: &Mat4) -> ObstaclePlace {
    let (_, rotation, position): (Vec3, Quat, Vec3) = bone.to_scale_rotation_translation();

    ObstaclePlace {
      position,
      rotation: rotation.normalize(),
    }
  }
}

impl Debug for BodyRagdoll {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("BodyRagdoll")
      .field("shape", &self.shape)
      .field("bones", &self.bones)
      .finish_non_exhaustive()
  }
}
