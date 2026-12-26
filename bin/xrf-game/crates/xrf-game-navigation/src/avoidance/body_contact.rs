use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;
use crate::crowd::crowd_body::CrowdBody;
use crate::navigation::navigation_location::NavigationLocation;

/// Keeps bodies solid: none moves into another, and none is pushed.
///
/// Each body may cross half the gap to another, measured from the start of the tick, so two that move at once never
/// meet.
pub(crate) struct BodyContact;

impl BodyContact {
  /// Times each neighbour is checked, as sliding off one may lead into another.
  const PASSES: usize = 2;

  /// Metres two bodies may press into each other, so that two stalkers can pass in a passage one cell wide.
  const SKIN: f32 = 0.02;

  /// Height in metres up or down past which a step is a ledge.
  const LEDGE_HEIGHT: f32 = 1.0;

  /// Metres kept from others at a landing, as they do not avoid a creature that comes down and may step nearer
  /// meanwhile.
  const LANDING_GAP: f32 = 0.1;

  /// Metres rounding may lead into another body.
  const TOLERANCE: f32 = 1e-5;

  /// Returns the part of `offset`, a tick's move of the context's creature, that others and the walls allow. The
  /// creature slides along both.
  pub(crate) fn limit(context: AvoidanceContext<'_>, offset: Vec3) -> Vec3 {
    let AvoidanceContext {
      grid, body, neighbours, ..
    } = context;
    let mut offset: Vec3 = offset;

    for _ in 0..Self::PASSES {
      for other in neighbours {
        if let Some(over) = Self::find_overstep(body, other, offset) {
          offset -= over;
        }
      }
    }

    if !Self::is_free(context, offset) {
      return Vec3::ZERO;
    }

    let Some(walk) = grid.raycast(body.position, body.level_vertex, body.position + offset) else {
      return Vec3::ZERO;
    };

    if !Self::is_landing_free(context, walk.location) {
      return Vec3::ZERO;
    }

    if !walk.is_blocked {
      return offset;
    }

    let reached: Vec3 = (walk.location.position - body.position).with_y(0.0);
    let left: Vec3 = offset - reached;

    // The edges of cells run along the axes, so a wall blocks one of the two.
    [Vec3::new(left.x, 0.0, 0.0), Vec3::new(0.0, 0.0, left.z)]
      .into_iter()
      .filter_map(|along| {
        grid.raycast(
          walk.location.position,
          Some(walk.location.level_vertex),
          walk.location.position + along,
        )
      })
      .filter(|slide| Self::is_landing_free(context, slide.location))
      .map(|slide| (slide.location.position - body.position).with_y(0.0))
      .chain([reached])
      .filter(|slid| Self::is_free(context, *slid))
      .max_by(|a, b| a.dot(offset).total_cmp(&b.dot(offset)))
      .unwrap_or(Vec3::ZERO)
  }

  /// Returns whether `landing` is free for the context's creature when it lies a ledge's height away, where bodies are
  /// on another floor and so no neighbours.
  fn is_landing_free(context: AvoidanceContext<'_>, landing: NavigationLocation) -> bool {
    let AvoidanceContext { crowd, body, .. } = context;

    (landing.position.y - body.position.y).abs() < Self::LEDGE_HEIGHT
      || crowd
        .find_beside(landing.position, body.radius, Self::LANDING_GAP)
        .all(|other| other.id == body.id)
  }

  /// Returns whether moving by `offset` leads into no neighbour.
  fn is_free(context: AvoidanceContext<'_>, offset: Vec3) -> bool {
    context.neighbours.iter().all(|other| {
      Self::find_overstep(context.body, other, offset)
        .is_none_or(|over| over.length_squared() <= Self::TOLERANCE * Self::TOLERANCE)
    })
  }

  /// Returns the part of `offset` that takes `body` past half the gap to `other`, or `None` when it stays short of
  /// that.
  fn find_overstep(body: &CrowdBody, other: &CrowdBody, offset: Vec3) -> Option<Vec3> {
    let way: Vec3 = body.measure_to(other);
    let distance: f32 = way.length();

    if distance == 0.0 {
      return None;
    }

    let normal: Vec3 = way / distance;
    let share: f32 = ((distance + Self::SKIN - body.radius - other.radius) / 2.0).max(0.0);
    let over: f32 = offset.dot(normal) - share;

    (over > 0.0).then_some(normal * over)
  }
}
