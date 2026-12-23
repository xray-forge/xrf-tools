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
  /// Most speed in m/s a part of a ragdoll goes at, as fast as a body ever falls.
  const MOST_PART_SPEED: f32 = 150.0;

  /// Most a part of a ragdoll spins at, in radians a second: just within the engine's limit, which it may round past.
  const MOST_PART_SPIN: f32 = oxijolt::limits::MAX_ANGULAR_VELOCITY * 0.999;

  /// Contacts kept room for a part of a ragdoll: the most it has with two bodies, 32 with each. One in a heap touches
  /// more bodies at a point or two each.
  const PART_CONTACTS: u32 = 64;

  /// Drops `ragdolls` for `step` seconds against the level's solid faces, `still` and one another, writing where each
  /// part ends and how it moves.
  ///
  /// Those near enough to touch fall in a world of their own, made from what they are given and gone after the step: a
  /// contact or a joint remembers nothing between steps. So a body read back from a save falls on bit for bit as one
  /// that never left, and this world is left as it was. The worlds step side by side on the caller's pool, and the same
  /// bodies in the same order give the same end whatever its size.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses a world, a body or its place.
  pub fn step_ragdolls(&self, step: f32, ragdolls: &mut [FallingRagdoll<'_>], still: &[StillBody<'_>]) -> XrfResult {
    let level: Option<&Shape> = self.solid_shape.as_deref();

    RagdollCluster::split(ragdolls, step)
      .into_par_iter()
      .try_for_each(|cluster| Self::step_cluster(level, step, cluster, still))
  }

  /// Drops the bodies of `cluster` in a world of `level` and those of `still` they may touch.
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
    // The level is one more.
    let bodies: u32 = parts + still.len() as u32 + 1;
    // Worlds are made and freed one at a time, each the slower the more it has room for.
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

  /// Makes `ragdoll` in `world` where its parts are, moving as they do.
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
