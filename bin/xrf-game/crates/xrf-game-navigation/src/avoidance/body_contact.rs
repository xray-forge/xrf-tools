use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;
use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;

/// Keeps bodies solid: none moves into another, and none is pushed.
///
/// Each body may cross half the gap to another, measured from the start of the tick, so two that move at once never
/// meet.
pub(crate) struct BodyContact;

impl BodyContact {
  /// Times each neighbour is checked, as sliding off one may lead into another.
  const PASSES: usize = 2;

  /// Metres a wall may press a body into another, so that two can pass in a passage only as wide as both.
  ///
  /// Bodies that walk at each other only touch, which leaves it to slide past.
  const SKIN: f32 = 0.02;

  /// Metres kept from others at a landing, as they do not avoid a creature that comes down and may step nearer
  /// meanwhile.
  const LANDING_GAP: f32 = 0.1;

  /// Metres rounding may lead into another body.
  const TOLERANCE: f32 = 1e-5;

  /// Returns the part of `offset`, a tick's move of the context's creature, that others and the walls allow. The
  /// creature slides along both.
  pub(crate) fn limit(context: AvoidanceContext<'_>, offset: Vec3) -> Vec3 {
    let AvoidanceContext {
      mesh,
      body,
      ground,
      neighbours,
      ..
    } = context;
    let mut offset: Vec3 = offset;

    for _ in 0..Self::PASSES {
      for other in neighbours {
        if let Some(over) = Self::find_overstep(body, other, offset, 0.0) {
          offset -= over;
        }
      }
    }

    if !Self::is_free(context, offset) {
      return Vec3::ZERO;
    }

    let to: Vec3 = body.position + offset;
    let slid: Vec3 = (mesh.move_along(ground, to).position - body.position).with_y(0.0);

    if Self::is_free(context, slid) {
      return slid;
    }

    // Sliding along the wall leads into somebody, so it goes up to the wall alone.
    let reached: Vec3 = (mesh.raycast(ground, to).location.position - body.position).with_y(0.0);

    if Self::is_free(context, reached) {
      reached
    } else {
      Vec3::ZERO
    }
  }

  /// Returns whether `landing`, under a ledge `body` stands on, has room for it in `crowd`.
  ///
  /// On a low ledge those beside the body are near the landing too. They stand clear of it already.
  pub(crate) fn is_landing_free(crowd: &Crowd, body: &CrowdBody, landing: Vec3) -> bool {
    crowd
      .find_beside(landing, body.radius, Self::LANDING_GAP)
      .all(|other| (other.position.y - body.position.y).abs() < (other.position.y - landing.y).abs())
  }

  /// Returns whether moving by `offset` leads into no neighbour.
  fn is_free(context: AvoidanceContext<'_>, offset: Vec3) -> bool {
    context.neighbours.iter().all(|other| {
      Self::find_overstep(context.body, other, offset, Self::SKIN)
        .is_none_or(|over| over.length_squared() <= Self::TOLERANCE * Self::TOLERANCE)
    })
  }

  /// Returns the part of `offset` that takes `body` past half the gap to `other`, or `None` when it stays short of
  /// that. The gap ends where they press `skin` metres into each other.
  fn find_overstep(body: &CrowdBody, other: &CrowdBody, offset: Vec3, skin: f32) -> Option<Vec3> {
    let way: Vec3 = body.measure_to(other);
    let distance: f32 = way.length();

    if distance == 0.0 {
      return None;
    }

    let normal: Vec3 = way / distance;
    let share: f32 = ((distance + skin - body.radius - other.radius) / 2.0).max(0.0);
    let over: f32 = offset.dot(normal) - share;

    (over > 0.0).then_some(normal * over)
  }
}
