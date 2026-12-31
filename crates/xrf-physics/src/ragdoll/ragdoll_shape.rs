use std::fmt::{self, Debug, Formatter};
use std::iter;

use oxijolt::{
  BodySettings, HingeConstraintSettings, MotionQuality, ObjectLayer, RagdollJoint, RagdollPart as JoltPart,
  RagdollSettings, SixDofAxis, SixDofConstraintAxis, SixDofConstraintSettings, Skeleton, SkeletonJoint, SwingType,
};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat3, Quat, Vec3};

use crate::jolt::jolt_vectors::JoltVectors;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::ragdoll::joint_range::JointRange;
use crate::ragdoll::ragdoll_part::RagdollPart;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::still_body::StillBody;
use crate::world::physics_world::PhysicsWorld;

/// Jointed form of a body that falls limp: the solid forms, masses and joints of its parts. It belongs to no world and
/// is shared by every body that uses it.
pub struct RagdollShape {
  settings: RagdollSettings,
  shapes: Vec<ObstacleShape>,
  parents: Vec<Option<usize>>,
  masses: Vec<f32>,
  /// Centre of mass of each part, in its own space.
  centers: Vec<Vec3>,
  mass: f32,
}

impl RagdollShape {
  /// Friction torque of a joint in N·m for each kilogram of its part. It makes a body crumple and come to rest instead
  /// of flailing.
  const JOINT_FRICTION: f32 = 0.3;

  /// Fraction of its spin a part loses each second.
  const ANGULAR_DAMPING: f32 = 0.1;

  /// Fastest spin a blow gives a body, in radians a second: about a turn a second, above which it tumbles like a toy.
  const MOST_THROW_SPIN: f32 = 6.0;

  /// Inertia in m² of a part about its own centre, that of a ball 0.15 m in radius, for each kilogram.
  const BALL_INERTIA: f32 = 0.009;

  /// Joins `parts` into one form, the root first and every other part after the one it hangs from.
  ///
  /// # Errors
  ///
  /// Returns an error for no parts, a part named before its parent, or one the engine refuses: no pieces, or a size,
  /// mass or placement out of its range.
  pub fn new(parts: &[RagdollPart]) -> XrfResult<Self> {
    if parts.first().is_none_or(|root| root.parent.is_some()) {
      return Err(XrfError::invalid("A ragdoll needs a first part that hangs from none"));
    }

    if let Some((index, _)) = parts
      .iter()
      .enumerate()
      .skip(1)
      .find(|(index, part)| part.parent.is_none_or(|parent| parent >= *index))
    {
      return Err(XrfError::invalid(format!(
        "Part {index} of a ragdoll hangs from no part before it"
      )));
    }

    let shapes: Vec<ObstacleShape> = parts
      .iter()
      .map(|part| ObstacleShape::new(&part.pieces))
      .collect::<XrfResult<_>>()?;
    let names: Vec<String> = (0..parts.len()).map(|part| part.to_string()).collect();
    let joints: Vec<SkeletonJoint<'_>> = parts
      .iter()
      .zip(&names)
      .map(|(part, name)| SkeletonJoint {
        name,
        parent: part.parent.and_then(|parent| u32::try_from(parent).ok()),
      })
      .collect();
    let built: Vec<JoltPart<'_>> = parts
      .iter()
      .zip(&shapes)
      .map(|(part, shape)| JoltPart {
        shape: shape.get_shape(),
        body: Self::create_body(part),
        joint: part.parent.map(|_| Self::create_joint(part)),
      })
      .collect();
    let skeleton: Skeleton = Skeleton::new(&joints).map_err(Self::create_error)?;

    Ok(Self {
      settings: RagdollSettings::new_stabilized(&skeleton, &built).map_err(Self::create_error)?,
      centers: shapes
        .iter()
        .map(|shape| JoltVectors::read_vector(shape.get_shape().center_of_mass()))
        .collect(),
      masses: parts.iter().map(|part| part.mass).collect(),
      mass: parts.iter().map(|part| part.mass).sum(),
      shapes,
      parents: parts.iter().map(|part| part.parent).collect(),
    })
  }

  /// Returns the number of parts.
  pub fn count_parts(&self) -> usize {
    self.shapes.len()
  }

  /// Returns the index of the part that `part` hangs from; `None` for the root and past the last part.
  pub fn get_parent(&self, part: usize) -> Option<usize> {
    self.parents.get(part).copied().flatten()
  }

  /// Returns the mass of all parts, in kilograms.
  pub fn get_mass(&self) -> f32 {
    self.mass
  }

  /// Returns the centre of mass of a body whose parts are at `places`.
  pub fn find_center(&self, places: impl IntoIterator<Item = ObstaclePlace>) -> Vec3 {
    iter::zip(places, iter::zip(&self.centers, &self.masses))
      .map(|(place, (center, mass))| (place.position + place.rotation * *center) * *mass)
      .sum::<Vec3>()
      / self.mass
  }

  /// Returns the velocity of the centre of mass of a body whose parts are in the states `parts`, in m/s. Only contacts
  /// and gravity change it.
  pub fn find_velocity(&self, parts: &[RigidBodyState]) -> Vec3 {
    iter::zip(parts, &self.masses)
      .map(|(part, mass)| part.linear_velocity * *mass)
      .sum::<Vec3>()
      / self.mass
  }

  /// Changes the velocity of a body whose parts are in the states `parts` by `change` m/s, as a blow whose impulse is
  /// `change` times the body's mass. With `struck`, the blow is at that part's centre and also spins the body, by at
  /// most 6 radians a second.
  pub fn throw(&self, parts: &mut [RigidBodyState], change: Vec3, struck: Option<usize>) {
    let center: Vec3 = self.find_center(parts.iter().map(RigidBodyState::get_place));
    let arms: Vec<Vec3> = iter::zip(&*parts, &self.centers)
      .map(|(part, own)| part.position + part.rotation * *own - center)
      .collect();
    let spin: Vec3 = struck
      .and_then(|part| arms.get(part))
      .map_or(Vec3::ZERO, |arm| {
        self.find_inertia(&arms).inverse() * arm.cross(change * self.mass)
      })
      .clamp_length_max(Self::MOST_THROW_SPIN);

    for (part, arm) in iter::zip(parts, arms) {
      part.linear_velocity += change + spin.cross(arm);
      part.angular_velocity += spin;
    }
  }

  /// Returns the inertia of a body whose parts' centres are at the offsets `arms` from its own, taking each part as a
  /// small ball.
  fn find_inertia(&self, arms: &[Vec3]) -> Mat3 {
    iter::zip(arms, &self.masses).fold(Mat3::ZERO, |inertia, (arm, mass)| {
      let across: Mat3 = Mat3::from_cols(*arm * arm.x, *arm * arm.y, *arm * arm.z);
      let about: Mat3 = Mat3::from_diagonal(Vec3::splat(arm.length_squared() + Self::BALL_INERTIA));

      inertia + (about - across) * *mass
    })
  }

  /// Returns the states of a body's parts at the places `to`, with the velocities that brought them there from `from`
  /// in `seconds`.
  pub fn find_motion(&self, from: &[ObstaclePlace], to: &[ObstaclePlace], seconds: f32) -> Vec<RigidBodyState> {
    iter::zip(iter::zip(from, to), &self.centers)
      .map(|((from, to), center)| {
        let way: Vec3 = to.position + to.rotation * *center - (from.position + from.rotation * *center);
        let turn: Quat = to.rotation * from.rotation.inverse();
        // Takes the shorter way round.
        let turn: Quat = if turn.w < 0.0 { -turn } else { turn };

        RigidBodyState {
          position: to.position,
          rotation: to.rotation,
          linear_velocity: way / seconds,
          angular_velocity: turn.to_scaled_axis() / seconds,
        }
      })
      .collect()
  }

  /// Iterates over the parts of a body at rest in the states `parts`, as still bodies for others to fall on.
  pub fn iter_still<'a>(&'a self, parts: &'a [RigidBodyState]) -> impl Iterator<Item = StillBody<'a>> {
    iter::zip(&self.shapes, parts).map(|(shape, part)| StillBody {
      shape,
      place: part.get_place(),
    })
  }

  /// Returns the solid form of each part.
  pub(crate) fn get_shapes(&self) -> &[ObstacleShape] {
    &self.shapes
  }

  pub(crate) fn get_settings(&self) -> &RagdollSettings {
    &self.settings
  }

  fn create_body(part: &RagdollPart) -> BodySettings {
    BodySettings::new_dynamic()
      .object_layer(ObjectLayer::MOVING)
      .position(JoltVectors::create_position(part.place.position))
      .rotation(JoltVectors::create_rotation(part.place.rotation))
      .mass(part.mass)
      .friction(PhysicsWorld::FALL_FRICTION)
      .angular_damping(Self::ANGULAR_DAMPING)
      // Thin limbs are swept, or a fast one would end a step under the ground.
      .motion_quality(MotionQuality::LinearCast)
  }

  /// Creates the joint at `part`'s origin about its own axes: a hinge, as for an elbow or a knee, when only one axis is
  /// free.
  fn create_joint(part: &RagdollPart) -> RagdollJoint {
    let ranges: [JointRange; 3] = part.ranges.map(JointRange::clamped);
    let axes: [oxijolt::Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z]
      .map(|axis| JoltVectors::create_vector((part.place.rotation * axis).normalize_or(axis)));
    let point: oxijolt::RVec3 = JoltVectors::create_position(part.place.position);
    let friction: f32 = Self::JOINT_FRICTION * part.mass;
    let mut free = (0..3).filter(|&axis| ranges[axis].is_free());

    if let (Some(axis), None) = (free.next(), free.next()) {
      return RagdollJoint::Hinge(
        HingeConstraintSettings::new(point, axes[axis], axes[(axis + 1) % 3])
          .limits(ranges[axis].min, ranges[axis].max)
          .max_friction_torque(friction),
      );
    }

    // The engine twists about its first axis and swings about the others. The part's own cyclic order is kept, so the
    // frame stays right-handed.
    let order: [usize; 3] = [0, 1, 2].map(|axis| (part.twist + axis) % 3);
    let settings: SixDofConstraintSettings = [
      SixDofConstraintAxis::TranslationX,
      SixDofConstraintAxis::TranslationY,
      SixDofConstraintAxis::TranslationZ,
    ]
    .into_iter()
    .fold(
      SixDofConstraintSettings::new(point, axes[order[0]], axes[order[1]]).swing_type(SwingType::Pyramid),
      |settings, axis| settings.axis(axis, SixDofAxis::Fixed),
    );

    RagdollJoint::SixDof(
      iter::zip(
        [
          SixDofConstraintAxis::RotationX,
          SixDofConstraintAxis::RotationY,
          SixDofConstraintAxis::RotationZ,
        ],
        order,
      )
      .fold(settings, |settings, (axis, own)| {
        let JointRange { min, max } = ranges[own];
        let state: SixDofAxis = if ranges[own].is_free() {
          SixDofAxis::Limited { min, max }
        } else {
          SixDofAxis::Fixed
        };

        settings.axis(axis, state).max_friction(axis, friction)
      }),
    )
  }

  fn create_error(error: impl fmt::Display) -> XrfError {
    XrfError::invalid(format!("A ragdoll does not build: {error}"))
  }
}

impl Debug for RagdollShape {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("RagdollShape")
      .field("parts", &self.shapes.len())
      .field("mass", &self.mass)
      .finish_non_exhaustive()
  }
}
