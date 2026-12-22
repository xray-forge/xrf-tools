use std::f32::consts::FRAC_1_SQRT_2;

use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;
use crate::avoidance::possible_meeting::PossibleMeeting;
use crate::avoidance::velocity_choice::VelocityChoice;

/// Picks the velocity closest to the wanted one that soon meets nobody, by scoring a fixed set of them (Detour
/// `dtObstacleAvoidanceQuery`). Every creature picks for itself from how all moved last, so the order they pick in
/// changes nothing.
pub(crate) struct VelocitySampler;

impl VelocitySampler {
  /// The directions tried, turned from the wanted one by eighths of a turn: the cosine and the sine of each.
  const DIRECTIONS: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [FRAC_1_SQRT_2, FRAC_1_SQRT_2],
    [0.0, 1.0],
    [-FRAC_1_SQRT_2, FRAC_1_SQRT_2],
    [-1.0, 0.0],
    [-FRAC_1_SQRT_2, -FRAC_1_SQRT_2],
    [0.0, -1.0],
    [FRAC_1_SQRT_2, -FRAC_1_SQRT_2],
  ];

  /// The parts of the wanted speed each direction is tried at.
  const SPEEDS: [f32; 3] = [1.0, 0.6, 0.25];

  /// How far ahead in seconds the ground must lead.
  const GROUND_HORIZON: f32 = 0.3;

  /// Returns the velocity the context's creature goes at to keep to `wanted`, which leads somewhere, and meet nobody.
  pub(crate) fn sample(context: AvoidanceContext<'_>, wanted: Vec3) -> Vec3 {
    if context.neighbours.is_empty() {
      return wanted;
    }

    let meetings: Vec<PossibleMeeting> = PossibleMeeting::list(context);
    let choice: VelocityChoice<'_> = VelocityChoice {
      wanted,
      most_speed: wanted.length(),
      travel: context.body.velocity.with_y(0.0),
      is_impatient: context.is_impatient,
      meetings: &meetings,
    };
    let mut best: Vec3 = Vec3::ZERO;
    let mut best_score: f32 = choice.score_below(Vec3::ZERO, f32::INFINITY).unwrap_or(f32::INFINITY);

    if let Some(score) = choice.score_below(wanted, best_score.next_up()) {
      best = wanted;
      best_score = score;
    }

    for part in Self::SPEEDS {
      for [cos, sin] in Self::DIRECTIONS {
        let velocity: Vec3 = Vec3::new(
          (wanted.x * cos - wanted.z * sin) * part,
          0.0,
          (wanted.x * sin + wanted.z * cos) * part,
        );

        if let Some(score) = choice.score_below(velocity, best_score)
          && Self::is_ground_ahead(context, velocity)
        {
          best = velocity;
          best_score = score;
        }
      }
    }

    best
  }

  /// Whether the ground leads on from the context's creature at `velocity`.
  fn is_ground_ahead(context: AvoidanceContext<'_>, velocity: Vec3) -> bool {
    let AvoidanceContext { grid, body, .. } = context;

    grid
      .raycast(
        body.position,
        body.level_vertex,
        body.position + velocity * Self::GROUND_HORIZON,
      )
      .is_some_and(|walk| !walk.is_blocked)
  }
}
