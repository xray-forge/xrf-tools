use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;

/// A neighbour as every velocity a creature may pick is scored against it, measured once for all of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PossibleMeeting {
  /// The way to it in the level's plane.
  pub(crate) way: Vec3,
  distance: f32,
  /// The distance squared less what they would touch at: below zero they already do.
  apart: f32,
  velocity: Vec3,
  /// How much meeting it matters to the creature.
  weight: f32,
}

impl PossibleMeeting {
  /// Neighbours weighed, the nearest first.
  const MOST_NEIGHBOURS: usize = 5;

  /// How far ahead in seconds a meeting is seen.
  const HORIZON: f32 = 2.0;

  /// Gap in metres kept to others.
  const GAP: f32 = 0.05;

  /// Weight of a meeting for each second it comes before the horizon, against straying from the wanted velocity by its
  /// speed.
  const MEETING_WEIGHT: f32 = 1.5;

  /// Weight of going straight at one already met.
  const PRESSING_WEIGHT: f32 = 3.0;

  /// Part of a meeting's weight for the one that keeps its way.
  const RIGHT_OF_WAY: f32 = 0.25;

  /// Lists whom the context's creature may meet.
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

  /// Scores how soon the creature going at `velocity`, at most at `most_speed`, meets the neighbour going on as it
  /// does.
  pub(crate) fn score(&self, velocity: Vec3, most_speed: f32) -> f32 {
    let closing: Vec3 = velocity - self.velocity;
    let approach: f32 = self.way.dot(closing);

    if approach <= 0.0 {
      return 0.0;
    }

    if self.apart < 0.0 {
      return Self::PRESSING_WEIGHT * self.weight * (approach / (self.distance * most_speed)).min(1.0);
    }

    // They touch where `speed * t^2 - 2 * approach * t + apart` is zero.
    let speed: f32 = closing.length_squared();
    let root: f32 = approach * approach - speed * self.apart;

    if root <= 0.0 {
      return 0.0;
    }

    let time: f32 = (approach - root.sqrt()) / speed;

    Self::MEETING_WEIGHT * self.weight * (Self::HORIZON - time).max(0.0)
  }
}
