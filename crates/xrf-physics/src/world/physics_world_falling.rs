use oxijolt::{BodyId, BodySettings, CollideShape, CollideShapeHit, QueryFilter, Shape, WorldSettings};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_math::glam::{Quat, Vec3};

use crate::jolt::jolt_vectors::JoltVectors;
use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::rigid::falling::Falling;
use crate::rigid::falling_body::FallingBody;
use crate::rigid::falling_cluster::FallingCluster;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::step_bounds::StepBounds;
use crate::rigid::still_body::StillBody;
use crate::world::physics_world::PhysicsWorld;

impl PhysicsWorld {
  /// Friction of what falls and of everything it falls on: a body lies still on a slope of up to 38 degrees.
  pub(crate) const FALL_FRICTION: f32 = 0.8;

  /// Highest speed of a falling body, in m/s, above any fall.
  const MOST_FALL_SPEED: f32 = 150.0;

  /// Highest spin of a falling body, in radians a second, just under the engine's limit, which rounding could exceed.
  const MOST_FALL_SPIN: f32 = oxijolt::limits::MAX_ANGULAR_VELOCITY * 0.999;

  /// Contacts reserved for each falling body: 32 with each of two others. One in a heap touches more bodies, at one or
  /// two points each.
  const BODY_CONTACTS: u32 = 64;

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
    self.step_falling(step, ragdolls, still)
  }

  /// Drops loose `bodies` for `step` seconds as [`Self::step_ragdolls`] drops ragdolls, and writes their new states.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses a world, a body, its mass or its place.
  pub fn step_bodies(&self, step: f32, bodies: &mut [FallingBody<'_>], still: &[StillBody<'_>]) -> XrfResult {
    self.step_falling(step, bodies, still)
  }

  /// Returns whether the box of `half_extents` metres about `center`, turned by `rotation`, touches any of `bodies`, in
  /// or out of this world.
  ///
  /// # Errors
  ///
  /// Returns an error when the box or a body is out of the engine's range, or an extent is not positive.
  pub fn is_box_in_bodies(
    center: Vec3,
    rotation: Quat,
    half_extents: Vec3,
    bodies: &[StillBody<'_>],
  ) -> XrfResult<bool> {
    if bodies.is_empty() {
      return Ok(false);
    }

    let count: u32 = bodies.len() as u32;
    let settings: WorldSettings = WorldSettings::default()
      .max_bodies(count)
      .max_body_pairs(count)
      .max_contact_constraints(count)
      .single_threaded();
    let mut world: oxijolt::PhysicsWorld = oxijolt::PhysicsWorld::new(settings).map_err(Self::create_error)?;

    for body in bodies {
      Self::insert_still(&mut world, body)?;
    }

    // Without rounding, the box also touches at its corners.
    let shape: Shape =
      Shape::new_box_with_convex_radius(JoltVectors::create_vector(half_extents), 0.0).map_err(Self::create_error)?;
    let hits: Vec<CollideShapeHit> = world
      .collide_shape(
        &CollideShape::new(
          &shape,
          JoltVectors::create_position(center),
          JoltVectors::create_rotation(rotation.normalize()),
        ),
        &QueryFilter::new(),
      )
      .map_err(Self::create_error)?;

    Ok(!hits.is_empty())
  }

  /// Creates `body` in `world`, never to move.
  fn insert_still(world: &mut oxijolt::PhysicsWorld, body: &StillBody<'_>) -> XrfResult {
    world
      .create_body(
        body.shape.get_shape(),
        &BodySettings::new_static()
          .friction(Self::FALL_FRICTION)
          .position(JoltVectors::create_position(body.place.position))
          .rotation(JoltVectors::create_rotation(body.place.rotation)),
      )
      .map(|_| ())
      .map_err(Self::create_error)
  }

  fn step_falling<T: Falling>(&self, step: f32, falling: &mut [T], still: &[StillBody<'_>]) -> XrfResult {
    let level: Option<&Shape> = self.solid_shape.as_deref();

    FallingCluster::split(falling, step)
      .into_par_iter()
      .try_for_each(|cluster| Self::step_cluster(level, step, cluster, still))
  }

  /// Drops the bodies of `cluster` in a world of `level` and the bodies of `still` they may touch.
  fn step_cluster<T: Falling>(
    level: Option<&Shape>,
    step: f32,
    cluster: FallingCluster<'_, T>,
    still: &[StillBody<'_>],
  ) -> XrfResult {
    let still: Vec<&StillBody<'_>> = still
      .iter()
      .filter(|body| cluster.meets(&StepBounds::of_still(body)))
      .collect();
    let moving: u32 = cluster.falling.iter().map(|body| body.get_states().len() as u32).sum();
    // One more for the level.
    let bodies: u32 = moving + still.len() as u32 + 1;
    // The engine makes and frees worlds one at a time, slower with more room, so each gets only the room it needs.
    let settings: WorldSettings = WorldSettings::default()
      .gravity(JoltVectors::create_vector(Self::GRAVITY))
      .velocity_steps(T::SOLVER.velocity_steps)
      .position_steps(T::SOLVER.position_steps)
      .penetration_slop(T::SOLVER.penetration_slop)
      .speculative_contact_distance(T::SOLVER.contact_distance)
      .max_bodies(bodies)
      .max_body_pairs(bodies.saturating_mul(bodies))
      .max_contact_constraints(moving.saturating_mul(Self::BODY_CONTACTS))
      .single_threaded();
    let mut world: oxijolt::PhysicsWorld = oxijolt::PhysicsWorld::new(settings).map_err(Self::create_error)?;

    if let Some(level) = level {
      world
        .create_body(level, &BodySettings::new_static().friction(Self::FALL_FRICTION))
        .map_err(Self::create_error)?;
    }

    for body in still {
      Self::insert_still(&mut world, body)?;
    }

    let ids: Vec<Vec<BodyId>> = cluster
      .falling
      .iter()
      .map(|body| Self::insert_falling(&mut world, *body))
      .collect::<XrfResult<_>>()?;
    let report = world
      .step_with_collision_steps(step, T::SOLVER.collision_steps)
      .map_err(Self::create_error)?;

    if !report.is_complete() {
      log::warn!("A step of falling bodies dropped contacts its buffers had no room for: {report:?}");
    }

    for (body, ids) in cluster.falling.into_iter().zip(ids) {
      for (state, id) in body.get_states_mut().iter_mut().zip(ids) {
        let body = world.body(id).map_err(Self::create_error)?;

        *state = RigidBodyState {
          position: JoltVectors::read_position(body.position()),
          rotation: JoltVectors::read_rotation(body.rotation()).normalize(),
          linear_velocity: JoltVectors::read_vector(body.linear_velocity()),
          angular_velocity: JoltVectors::read_vector(body.angular_velocity()),
        };
      }
    }

    Ok(())
  }

  /// Creates the bodies of `falling` in `world` with their places and velocities.
  fn insert_falling<T: Falling>(world: &mut oxijolt::PhysicsWorld, falling: &T) -> XrfResult<Vec<BodyId>> {
    let ids: Vec<BodyId> = falling.insert(world)?;

    for (state, id) in falling.get_states().iter().zip(&ids) {
      let velocity: Vec3 = state.linear_velocity.clamp_length_max(Self::MOST_FALL_SPEED);
      let spin: Vec3 = state.angular_velocity.clamp_length_max(Self::MOST_FALL_SPIN);
      let mut body = world.body_mut(*id).map_err(Self::create_error)?;

      body
        .set_linear_velocity(JoltVectors::create_vector(velocity))
        .map_err(Self::create_error)?;
      body
        .set_angular_velocity(JoltVectors::create_vector(spin))
        .map_err(Self::create_error)?;
    }

    Ok(ids)
  }
}
