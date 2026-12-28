use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;
use crate::avoidance::velocity_choice::VelocityChoice;

/// Neighbour a creature may meet, measured once for scoring every velocity against it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PossibleMeeting {
  /// Offset to the neighbour in the level's plane.
  pub(crate) way: Vec3,
  distance: f32,
  /// Squared distance less the square of the distance at which they meet, [`Self::GAP`] included; negative when they
  /// already do.
  apart: f32,
  velocity: Vec3,
  /// Factor on the scores of this meeting.
  weight: f32,
}

impl PossibleMeeting {
  /// Most neighbours weighed, the nearest first.
  const MOST_NEIGHBOURS: usize = 5;

  /// Seconds ahead a meeting is seen.
  const HORIZON: f32 = 2.0;

  /// Metres kept to others.
  const GAP: f32 = 0.05;

  /// Score of a meeting for each second it comes before the horizon. Straying from the wanted velocity by its whole
  /// speed scores 1.
  const MEETING_WEIGHT: f32 = 1.5;

  /// Score of going straight at a neighbour already met.
  const PRESSING_WEIGHT: f32 = 3.0;

  /// Factor on a meeting for the creature that keeps its way.
  const RIGHT_OF_WAY: f32 = 0.25;

  /// Returns the nearest neighbours the context's creature may meet.
  pub(crate) fn list(context: AvoidanceContext<'_>) -> Vec<Self> {
    let AvoidanceContext { body, neighbours, .. } = context;

    neighbours
      .iter()
      .take(Self::MOST_NEIGHBOURS)
      .map(|other| {
        let way: Vec3 = body.measure_to(other);
        let reach: f32 = body.radius + other.radius + Self::GAP;

        Self {
          way,
          distance: way.length(),
          apart: way.length_squared() - reach * reach,
          velocity: other.velocity.with_y(0.0),
          weight: if body.keeps_way(other) { Self::RIGHT_OF_WAY } else { 1.0 },
        }
      })
      .collect()
  }

  /// Scores how soon the creature of `choice` meets the neighbour at `velocity`, while the neighbour keeps its own.
  ///
  /// A meeting past the creature's next turn scores nothing, as it goes another way by then.
  pub(crate) fn score(&self, velocity: Vec3, choice: &VelocityChoice<'_>) -> f32 {
    let closing: Vec3 = velocity - self.velocity;
    let approach: f32 = self.way.dot(closing);

    if approach <= 0.0 {
      return 0.0;
    }

    if self.apart < 0.0 {
      return Self::PRESSING_WEIGHT * self.weight * (approach / (self.distance * choice.most_speed)).min(1.0);
    }

    // They touch where `speed * t^2 - 2 * approach * t + apart` is zero.
    let speed: f32 = closing.length_squared();
    let root: f32 = approach * approach - speed * self.apart;

    if root <= 0.0 {
      return 0.0;
    }

    let time: f32 = (approach - root.sqrt()) / speed;

    if velocity.length() * time > choice.turn_distance {
      return 0.0;
    }

    Self::MEETING_WEIGHT * self.weight * (Self::HORIZON - time).max(0.0)
  }
}
