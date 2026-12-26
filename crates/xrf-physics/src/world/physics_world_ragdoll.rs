use oxijolt::{Activation, BodyId, BodySettings, JointTransform, RVec3, RagdollId, Shape, SkeletonPose, WorldSettings};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_math::glam::Vec3;

use crate::jolt::jolt_vectors::JoltVectors;
use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::ragdoll_cluster::RagdollCluster;
use crate::ragdoll::ragdoll_shape::RagdollShape;
use crate::ragdoll::rigid_body_state::RigidBodyState;
use crate::ragdoll::step_bounds::StepBounds;
use crate::ragdoll::still_body::StillBody;
use crate::world::physics_world::PhysicsWorld;

impl PhysicsWorld {
  /// Highest speed of a ragdoll's part, in m/s, above any fall.
  const MOST_PART_SPEED: f32 = 150.0;

  /// Highest spin of a ragdoll's part, in radians a second, just under the engine's limit, which rounding could exceed.
  const MOST_PART_SPIN: f32 = oxijolt::limits::MAX_ANGULAR_VELOCITY * 0.999;

  /// Contacts reserved for each part of a ragdoll: 32 with each of two bodies. A part in a heap touches more bodies, at
  /// one or two points each.
  const PART_CONTACTS: u32 = 64;

  /// Drops `ragdolls` for `step` seconds against the level's solid faces, `still` and one another, and writes the new
  /// state of each part.
  ///
  /// Bodies near enough to touch fall in a temporary world of their own, freed after the step, so no contact or joint
  /// state is kept between steps and this world does not change. A body restored from saved states therefore falls on
  /// bit for bit as one that was never saved. The worlds step in parallel on the caller's pool, and the same bodies in
  /// the same order give the same result at any pool size.
  ///
  /// # Errors
  ///
  /// Returns an error when a ragdoll's states do not match its form's parts, or the engine refuses a world, a body or
  /// its place.
  pub fn step_ragdolls(&self, step: f32, ragdolls: &mut [FallingRagdoll<'_>], still: &[StillBody<'_>]) -> XrfResult {
    let level: Option<&Shape> = self.solid_shape.as_deref();

    RagdollCluster::split(ragdolls, step)
      .into_par_iter()
      .try_for_each(|cluster| Self::step_cluster(level, step, cluster, still))
  }

  /// Drops the bodies of `cluster` in a world of `level` and the bodies of `still` they may touch.
  fn step_cluster(
    level: Option<&Shape>,
    step: f32,
    cluster: RagdollCluster<'_, '_>,
    still: &[StillBody<'_>],
  ) -> XrfResult {
    let still: Vec<&StillBody<'_>> = still
      .iter()
      .filter(|body| cluster.meets(&StepBounds::of_still(body)))
      .collect();
    let parts: u32 = cluster.ragdolls.iter().map(|ragdoll| ragdoll.parts.len() as u32).sum();
    // One more for the level.
    let bodies: u32 = parts + still.len() as u32 + 1;
    // The engine makes and frees worlds one at a time, slower with more room, so each gets only the room it needs.
    let settings: WorldSettings = WorldSettings::default()
      .gravity(JoltVectors::create_vector(Self::GRAVITY))
      .max_bodies(bodies)
      .max_body_pairs(bodies.saturating_mul(bodies))
      .max_contact_constraints(parts.saturating_mul(Self::PART_CONTACTS))
      .single_threaded();
    let mut world: oxijolt::PhysicsWorld = oxijolt::PhysicsWorld::new(settings).map_err(Self::create_error)?;

    if let Some(level) = level {
      world
        .create_body(level, &BodySettings::new_static().friction(RagdollShape::FRICTION))
        .map_err(Self::create_error)?;
    }

    for body in still {
      world
        .create_body(
          body.shape.get_shape(),
          &BodySettings::new_static()
            .friction(RagdollShape::FRICTION)
            .position(JoltVectors::create_position(body.place.position))
            .rotation(JoltVectors::create_rotation(body.place.rotation)),
        )
        .map_err(Self::create_error)?;
    }

    let ids: Vec<RagdollId> = cluster
      .ragdolls
      .iter()
      .map(|ragdoll| Self::insert_ragdoll(&mut world, ragdoll))
      .collect::<XrfResult<_>>()?;
    let report = world.step(step).map_err(Self::create_error)?;

    if !report.is_complete() {
      log::warn!("A step of falling bodies dropped contacts its buffers had no room for: {report:?}");
    }

    for (ragdoll, id) in cluster.ragdolls.into_iter().zip(ids) {
      let made = world.ragdoll(id).map_err(Self::create_error)?;

      for (part, id) in ragdoll.parts.iter_mut().zip(made.body_ids()) {
        let body = world.body(*id).map_err(Self::create_error)?;

        *part = RigidBodyState {
          position: JoltVectors::read_position(body.position()),
          rotation: JoltVectors::read_rotation(body.rotation()).normalize(),
          linear_velocity: JoltVectors::read_vector(body.linear_velocity()),
          angular_velocity: JoltVectors::read_vector(body.angular_velocity()),
        };
      }
    }

    Ok(())
  }

  /// Creates `ragdoll` in `world` with its parts' places and velocities.
  fn insert_ragdoll(world: &mut oxijolt::PhysicsWorld, ragdoll: &FallingRagdoll<'_>) -> XrfResult<RagdollId> {
    if ragdoll.parts.len() != ragdoll.shape.count_parts() {
      return Err(XrfError::invalid(format!(
        "A ragdoll of {} parts is given {}",
        ragdoll.shape.count_parts(),
        ragdoll.parts.len()
      )));
    }

    let pose: SkeletonPose = SkeletonPose {
      root_offset: RVec3::ZERO,
      joints: ragdoll
        .parts
        .iter()
        .map(|part| JointTransform {
          translation: JoltVectors::create_vector(part.position),
          rotation: JoltVectors::create_rotation(part.rotation),
        })
        .collect(),
    };
    let id: RagdollId = world
      .create_ragdoll(ragdoll.shape.get_settings(), Some(&pose), Activation::Activate)
      .map_err(Self::create_error)?;
    let bodies: Vec<BodyId> = world.ragdoll(id).map_err(Self::create_error)?.body_ids().to_vec();

    for (part, body) in ragdoll.parts.iter().zip(bodies) {
      let velocity: Vec3 = part.linear_velocity.clamp_length_max(Self::MOST_PART_SPEED);
      let spin: Vec3 = part.angular_velocity.clamp_length_max(Self::MOST_PART_SPIN);
      let mut body = world.body_mut(body).map_err(Self::create_error)?;

      body
        .set_linear_velocity(JoltVectors::create_vector(velocity))
        .map_err(Self::create_error)?;
      body
        .set_angular_velocity(JoltVectors::create_vector(spin))
        .map_err(Self::create_error)?;
    }

    Ok(id)
  }
}
