use xrf_error::XrfResult;
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::Aabb;
use xrf_math::glam::Vec3;
use xrf_physics::{FallingBody, ObstacleShape, PhysicsWorld, StillBody};

use crate::rigid::rigid_bodies_context::RigidBodiesContext;
use crate::rigid::rigid_body::RigidBody;
use crate::rigid::rigid_body_motion::RigidBodyMotion;

/// Falls of loose objects: from the hand that drops them, when one they touch is taken, or when another hits them,
/// until they come to rest.
///
/// An object that falls has a [`RigidBody`] row and is no obstacle. It collides with the level, with props at rest and
/// with whatever else falls, and passes through creatures, so nothing dropped sticks to who dropped it. At rest it
/// loses its row, and stands as a still obstacle where it lies.
#[derive(Debug)]
pub struct RigidBodies;

impl RigidBodies {
  /// Metres around a falling object within which props may stop it.
  pub(crate) const REACH: f32 = 4.0;

  /// Metres within which two boxes count as touching, over the depth that bodies at rest sink into each other.
  pub(crate) const TOUCH_MARGIN: f32 = 0.03;

  /// Metres above an origin from which the ground under it is looked for, as one at rest may have sunk into its face.
  const GROUND_MARGIN: f32 = 0.1;

  /// Metres under the level's lowest face past which nothing can stop a fall.
  const FALL_OUT_DEPTH: f32 = 5.0;

  /// Moves every online object that falls through the tick, in id order, and ends the falls of those that came to rest.
  ///
  /// Run it after the obstacles are synced. The objects near enough to touch fall in parallel on the caller's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics refuses a body.
  pub fn step(context: &mut RigidBodiesContext<'_>) -> XrfResult {
    if context.bodies.is_empty() {
      return Ok(());
    }

    let seconds: f32 = context.time.step.as_secs_f32();

    Self::wake_hit(context, seconds);

    let mut motions: Vec<RigidBodyMotion> = Self::list_motions(context);
    let centers: Vec<Vec3> = motions.iter().map(RigidBodyMotion::get_position).collect();
    let still: Vec<StillBody<'_>> = context
      .obstacles
      .list_props_near(&centers, Self::REACH)
      .into_iter()
      // An item just hit is an obstacle until the next sync.
      .filter(|(id, _)| !context.bodies.contains(*id))
      .map(|(_, body)| body)
      .collect();
    let mut falling: Vec<FallingBody<'_>> = motions
      .iter_mut()
      .map(|motion| FallingBody {
        shape: &motion.shape,
        mass: motion.mass,
        state: &mut motion.state,
      })
      .collect();

    context.physics.step_bodies(seconds, &mut falling, &still)?;

    let after: Vec<RigidBody> = motions.iter().map(|motion| motion.find_after(seconds)).collect();
    let is_resting: Vec<bool> = Self::find_resting(&motions, &after);

    for ((motion, after), is_resting) in motions.iter().zip(after).zip(is_resting) {
      Self::apply(context, motion, after, is_resting);
    }

    Ok(())
  }

  /// Returns the online objects that fall, in id order. One whose visual gives no shell any more is laid down instead.
  fn list_motions(context: &mut RigidBodiesContext<'_>) -> Vec<RigidBodyMotion> {
    let falling: Vec<(ObjectId, RigidBody)> = context
      .bodies
      .iter()
      .filter(|(id, _)| context.objects.is_online(*id))
      .map(|(id, body)| (id, *body))
      .collect();
    let mut motions: Vec<RigidBodyMotion> = Vec::with_capacity(falling.len());

    for (id, before) in falling {
      let Some(place) = context.objects.get_place(id) else {
        continue;
      };
      let Some(shape) = Self::find_shape(context, id) else {
        Self::lay_down(context, id, place, before.origin);

        continue;
      };

      motions.push(RigidBodyMotion {
        id,
        shape,
        mass: (context.get_mass)(context.objects, id),
        place,
        state: before.to_state(place.position),
        before,
      });
    }

    motions
  }

  /// Returns which of `motions`, now `after`, come to rest: those that are calm or worn out, and touch none that is
  /// neither. One lying on a body that moves would be left in the air.
  pub(crate) fn find_resting(motions: &[RigidBodyMotion], after: &[RigidBody]) -> Vec<bool> {
    let bounds: Vec<Aabb> = motions.iter().map(RigidBodyMotion::find_bounds).collect();
    let mut is_resting: Vec<bool> = after
      .iter()
      .map(|after| RigidBodyMotion::is_calm(after) || RigidBodyMotion::is_worn_out(after))
      .collect();
    let mut moving: Vec<usize> = (0..motions.len()).filter(|&body| !is_resting[body]).collect();

    while let Some(mover) = moving.pop() {
      for body in 0..motions.len() {
        if is_resting[body] && Self::is_touching(&bounds[body], &bounds[mover]) {
          is_resting[body] = false;
          moving.push(body);
        }
      }
    }

    is_resting
  }

  /// Moves the object of `motion` where the step left it with the motion `after`, which it loses at rest.
  fn apply(context: &mut RigidBodiesContext<'_>, motion: &RigidBodyMotion, after: RigidBody, is_resting: bool) {
    let RigidBodyMotion { id, place, state, .. } = motion;

    if !PhysicsWorld::is_in_frame(state.position) || Self::is_out_of_level(context.physics, state.position) {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!("Object {id} fell out of the level at {}", place.position);
      Self::lay_down(
        context,
        *id,
        ObjectPlace {
          position: after.origin + Vec3::Y * Self::GROUND_MARGIN,
          ..*place
        },
        after.origin,
      );

      return;
    }

    context.objects.move_to(
      *id,
      ObjectPlace {
        position: state.position,
        direction: ObjectPlace::get_angles(state.rotation),
        ..*place
      },
    );

    if is_resting {
      context.bodies.remove(*id);
    } else {
      context.bodies.insert(*id, after, context.time.tick);
    }
  }

  /// Lays object `id` upright on the level under `place` and ends its fall. Where there is nothing to lie on, it is
  /// laid at the height of `origin`.
  pub(crate) fn lay_down(context: &mut RigidBodiesContext<'_>, id: ObjectId, place: ObjectPlace, origin: Vec3) {
    let ground: Option<f32> = Self::find_ground(context.physics, place.position);

    context.bodies.remove(id);
    context.objects.teleport_to(
      id,
      ObjectPlace {
        position: place.position.with_y(ground.unwrap_or(origin.y)),
        direction: Vec3::Y * place.direction.y,
        ..place
      },
      TeleportCause::Drop,
    );
  }

  /// Returns the height of the first solid face of the level under `point`.
  fn find_ground(physics: &PhysicsWorld, point: Vec3) -> Option<f32> {
    // Past the lowest face, so one at that height is still met.
    let depth: f32 = point.y - physics.get_level_bounds()?.min.y + 1.0;

    if depth <= 0.0 {
      return None;
    }

    let fall: f32 = physics.cast_solid_ray(point, Vec3::NEG_Y * depth).ok().flatten()?;

    Some(point.y - fall)
  }

  fn is_out_of_level(physics: &PhysicsWorld, position: Vec3) -> bool {
    physics
      .get_level_bounds()
      .is_none_or(|bounds| position.y < bounds.min.y - Self::FALL_OUT_DEPTH)
  }

  /// Returns the shell of object `id`, which its visual gives; `None` for one without.
  pub(crate) fn find_shape(context: &mut RigidBodiesContext<'_>, id: ObjectId) -> Option<ObstacleShape> {
    let visual = context.objects.get_visuals().get(id)?;

    context.shells.find_or_read(&visual.name).ok().cloned()
  }

  /// Returns whether two boxes touch or nearly do.
  pub(crate) fn is_touching(one: &Aabb, other: &Aabb) -> bool {
    let is_near = |min: f32, max: f32| min <= max + Self::TOUCH_MARGIN;

    is_near(one.min.x, other.max.x)
      && is_near(other.min.x, one.max.x)
      && is_near(one.min.y, other.max.y)
      && is_near(other.min.y, one.max.y)
      && is_near(one.min.z, other.max.z)
      && is_near(other.min.z, one.max.z)
  }
}
