use xrf_math::glam::Vec3;

use crate::avoidance::possible_meeting::PossibleMeeting;

/// Scoring of a creature's velocities by the change from the wanted and the last one, and by the neighbours it soon
/// meets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VelocityChoice<'a> {
  pub(crate) wanted: Vec3,
  /// Speed of the wanted velocity, the highest the creature takes.
  pub(crate) most_speed: f32,
  /// Metres to the turn or goal the creature heads for.
  pub(crate) turn_distance: f32,
  /// Last velocity of the creature, in the level's plane.
  pub(crate) travel: Vec3,
  pub(crate) is_impatient: bool,
  pub(crate) meetings: &'a [PossibleMeeting],
}

impl VelocityChoice<'_> {
  /// Weight of a change from the last velocity, so a creature keeps to its choice.
  const CHANGE_WEIGHT: f32 = 0.3;

  /// Weight of standing for a creature that waited long.
  const WAITING_WEIGHT: f32 = 1.0;

  /// Score of passing another on the other side than so far.
  const SIDE_WEIGHT: f32 = 0.1;

  /// Speed in m/s above which a creature passes others on a side.
  const LEAST_PASSING_SPEED: f32 = 0.05;

  /// Scores `velocity`, lower being better, or returns `None` when it is no better than `best`.
  ///
  /// A meeting only adds to the score, so scoring ends as soon as that shows.
  pub(crate) fn score_below(&self, velocity: Vec3, best: f32) -> Option<f32> {
    let Self { wanted, travel, .. } = *self;
    let stray: f32 = (velocity - wanted).length_squared() + Self::CHANGE_WEIGHT * (velocity - travel).length_squared();
    let is_passing: bool = travel.length_squared() > Self::LEAST_PASSING_SPEED * Self::LEAST_PASSING_SPEED;
    let mut score: f32 = stray / wanted.length_squared();

    if self.is_impatient {
      score += Self::WAITING_WEIGHT * (1.0 - (velocity.length_squared() / wanted.length_squared()).sqrt());
    }

    for meeting in self.meetings {
      if score >= best {
        return None;
      }

      let is_left = |velocity: Vec3| meeting.way.x * velocity.z - meeting.way.z * velocity.x > 0.0;

      score += meeting.score(velocity, self);

      if is_passing && is_left(velocity) != is_left(travel) {
        score += Self::SIDE_WEIGHT;
      }
    }

    (score < best).then_some(score)
  }
}
