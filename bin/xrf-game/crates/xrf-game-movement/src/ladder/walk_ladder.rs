use std::f32::consts::{FRAC_1_SQRT_2, PI};

use xrf_game_objects::{ObjectRegistry, PlacementKey};
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::ladder::ladder_climb::LadderClimb;
use crate::ladder::ladder_climber::LadderClimber;
use crate::ladder::movement_ladder::MovementLadder;

/// Ladder the walking actor holds, by the placement of its object, and the stage of climbing it (`CElevatorState`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct WalkLadder {
  #[state(required)]
  pub placement: PlacementKey,
  #[state(required)]
  pub climb: LadderClimb,
}

impl WalkLadder {
  /// Metres from a ladder end within which the actor is near it (`getting_on_dist`).
  const NEAR_DISTANCE: f32 = 0.3;

  /// Metres to a ladder end along the run at which climbing stops there (`stop_climbing_dist`).
  const END_DISTANCE: f32 = 0.1;

  /// Metres from the run at which the actor lets go (`out_dist`).
  const OUT_DISTANCE: f32 = 1.5;

  /// Metres after which a departing actor lets go of the ladder (`depart_dist`).
  const DEPART_DISTANCE: f32 = 2.0;
  /// Seconds after which a departing actor lets go of the ladder (`depart_time`).
  const DEPART_SECONDS: f32 = 3.0;

  /// Sine of the angle below level, 20°, past which the view counts as looking down a ladder (`lookup_angle_sine`).
  const LOOK_UP_SINE: f32 = 0.342_020_14;

  /// Least downward component of the view direction to climb down from the top. X-Ray compares it with π/20.
  const LOOK_DOWN: f32 = PI / 20.0;

  /// Smallest push that counts as one (`EPS_L`).
  const PUSH: f32 = 0.001;

  /// Returns the ladder to hold: `held`, or a nearer one of `ladders` that `climber` touches within reach
  /// (`SetElevator`).
  ///
  /// A new hold starts at [`LadderClimb::Touching`]. Lets `held` go only when its object is gone from `objects`; the
  /// rest is for [`Self::update`]. A ladder without an object cannot be held, such as one added after the game was
  /// saved.
  pub(crate) fn find(
    held: Option<Self>,
    ladders: &[MovementLadder],
    objects: &ObjectRegistry,
    climber: &LadderClimber,
  ) -> Option<Self> {
    let is_placed = |placement: &PlacementKey| objects.find_by_placement(placement.as_str()).is_some();
    let held: Option<Self> = held.filter(|held| is_placed(&held.placement));
    let mut nearest: Option<f32> = held
      .as_ref()
      .and_then(|held| held.find_ladder(ladders))
      .map(|ladder| ladder.get_way_to_axis(climber.foot).length());
    let mut found: Option<Self> = held;

    for ladder in ladders {
      let distance: f32 = ladder.get_way_to_axis(climber.foot).length();

      if !ladder.is_touched(climber.foot, climber.radius, climber.height)
        || distance > Self::OUT_DISTANCE
        || found.as_ref().is_some_and(|found| found.placement == ladder.placement)
        || nearest.is_some_and(|nearest| nearest < distance)
        || !is_placed(&ladder.placement)
      {
        continue;
      }

      nearest = Some(distance);
      found = Some(Self {
        placement: ladder.placement.clone(),
        climb: LadderClimb::Touching,
      });
    }

    found
  }

  /// Returns the ladder held among the level's `ladders`; `None` for one the level no longer has.
  pub(crate) fn find_ladder<'a>(&self, ladders: &'a [MovementLadder]) -> Option<&'a MovementLadder> {
    ladders.iter().find(|ladder| ladder.placement == self.placement)
  }

  /// Returns this hold after a step of `seconds` by `climber` on `ladder`, or `None` once it lets go (`PhTune`).
  pub(crate) fn update(self, ladder: &MovementLadder, climber: &LadderClimber, seconds: f32) -> Option<Self> {
    let climb: Option<LadderClimb> = match self.climb {
      LadderClimb::Touching => Self::update_touching(ladder, climber),
      LadderClimb::NearUpper => Self::update_near_upper(ladder, climber),
      LadderClimb::NearLower => Self::update_near_lower(ladder, climber),
      LadderClimb::ClimbingUp => Self::update_climbing_up(ladder, climber),
      LadderClimb::ClimbingDown => Self::update_climbing_down(ladder, climber),
      LadderClimb::Departing { from, seconds: held } => Self::update_departing(ladder, climber, from, held + seconds),
    };

    climb.map(|climb| Self { climb, ..self })
  }

  /// Returns the direction the keys move `climber` in on `ladder`, or `None` when they move it along the ground
  /// (`GetControlDir`).
  ///
  /// Near an end, that is toward the end when the actor looks and walks to it. While climbing, it is along the run.
  pub(crate) fn get_control_direction(&self, ladder: &MovementLadder, climber: &LadderClimber) -> Option<Vec3> {
    let towards = |point: Vec3| {
      let way: Vec3 = point - climber.foot;

      (climber.is_looking_along(way) && way.length() > Self::PUSH && climber.control.dot(way) > 0.0)
        .then(|| way.normalize())
    };
    let to_axis: Vec3 = ladder.get_way_to_axis(climber.foot).normalize_or_zero();
    let axis: Vec3 = ladder.axis.normalize_or_zero();

    match self.climb {
      LadderClimb::Touching | LadderClimb::Departing { .. } => None,
      LadderClimb::NearUpper => towards(ladder.get_upper_point()),
      LadderClimb::NearLower => towards(ladder.get_lower_point()),
      LadderClimb::ClimbingUp => Some((axis + to_axis).normalize_or_zero()),
      LadderClimb::ClimbingDown => ladder
        .is_before(climber.foot, climber.radius, 0.0)
        .then(|| (to_axis - axis).normalize_or_zero()),
    }
  }

  /// Returns the push of `climber` along `ladder`, up positive (`ClimbDirection`).
  ///
  /// A push toward the ladder climbs, unless the view is more than 20° below level, and one away from it descends. A
  /// push under [`Self::PUSH`] gives zero, which callers take as descending; a sideways push off a ladder not quite
  /// square to the axes falls under this.
  fn get_climb_direction(ladder: &MovementLadder, climber: &LadderClimber) -> f32 {
    let push: f32 = climber.control.dot(ladder.get_way_to_plane(climber.foot));

    if push > Self::PUSH {
      push * (climber.look.y + Self::LOOK_UP_SINE)
    } else if push < -Self::PUSH {
      push
    } else {
      0.0
    }
  }

  /// Returns whether `climber` pushes mostly sideways across `ladder`, stepping off it (`clbDepart`).
  fn is_stepping_off(ladder: &MovementLadder, climber: &LadderClimber) -> bool {
    let to_axis: f32 = ladder.get_way_to_axis(climber.foot).length();
    let control: Vec3 = climber.control.normalize_or_zero();

    to_axis > 0.0 && control != Vec3::ZERO && control.dot(ladder.normal.normalize_or_zero()).abs() < FRAC_1_SQRT_2
  }

  /// Returns the stage after touching (`UpdateStNone`).
  ///
  /// The actor climbs, up or down by its push, when it stands before the ladder, touches it and looks at it. Otherwise
  /// it is near the end it stands by, if any.
  fn update_touching(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let foot: Vec3 = climber.foot;

    if ladder.is_before(foot, climber.radius, 0.0)
      && ladder.is_in_touch(foot, climber.radius)
      && climber.is_looking_along(ladder.get_way_to_plane(foot))
    {
      return Some(if Self::get_climb_direction(ladder, climber) > 0.0 {
        LadderClimb::ClimbingUp
      } else {
        LadderClimb::ClimbingDown
      });
    }

    Some(Self::find_near_end(ladder, climber).unwrap_or(LadderClimb::Touching))
  }

  /// Returns the stage after being near the upper end (`UpdateStNearUp`): climbing down when looking down at the
  /// ladder, or `None` far from the end.
  fn update_near_upper(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let foot: Vec3 = climber.foot;

    if (ladder.get_upper_point() - foot).length() - climber.radius > Self::OUT_DISTANCE {
      return None;
    }

    let is_climbing_down: bool = ladder.is_in_touch(foot, climber.radius)
      && climber.look.y < -Self::LOOK_DOWN
      && ladder.get_way_to_plane(foot).length() > climber.radius / 3.0
      && ladder.is_before(foot, climber.radius, 0.1);

    Some(if is_climbing_down {
      LadderClimb::ClimbingDown
    } else {
      LadderClimb::NearUpper
    })
  }

  /// Returns the stage after being near the lower end (`UpdateStNearDown`): climbing up when looking and walking at the
  /// ladder, or `None` far from the end.
  fn update_near_lower(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let foot: Vec3 = climber.foot;
    let way: Vec3 = ladder.get_lower_point() - foot;

    if way.length() - climber.radius > Self::OUT_DISTANCE {
      return None;
    }

    let is_climbing_up: bool = ladder.is_in_touch(foot, climber.radius)
      && climber.is_looking_along(way)
      && way.dot(climber.control) > 0.0
      && Self::get_climb_direction(ladder, climber) > 0.0
      && ladder.is_before(foot, climber.radius, 0.0);

    Some(if is_climbing_up {
      LadderClimb::ClimbingUp
    } else {
      LadderClimb::NearLower
    })
  }

  /// Returns the stage after climbing up (`UpdateStClimbingUp`).
  ///
  /// A push down turns it, a sideways push steps off, and passing the top ends near it. Returns `None` far from the
  /// run.
  fn update_climbing_up(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let foot: Vec3 = climber.foot;
    let mut climb: LadderClimb = LadderClimb::ClimbingUp;

    if Self::get_climb_direction(ladder, climber) < 0.0 && ladder.is_before(foot, climber.radius, 0.0) {
      climb = LadderClimb::ClimbingDown;
    }

    if Self::is_stepping_off(ladder, climber) {
      climb = Self::depart(climber);
    }

    if ladder.get_distance_to_upper(foot) + climber.radius < Self::END_DISTANCE {
      climb = LadderClimb::NearUpper;
    }

    (ladder.get_way_to_axis(foot).length() - climber.radius <= Self::OUT_DISTANCE).then_some(climb)
  }

  /// Returns the stage after climbing down (`UpdateStClimbingDown`).
  ///
  /// A push up turns it, a sideways push steps off, and reaching the bottom ends near it. Returns `None` far from the
  /// run or above the top.
  fn update_climbing_down(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let foot: Vec3 = climber.foot;
    let mut climb: LadderClimb = LadderClimb::ClimbingDown;

    if Self::get_climb_direction(ladder, climber) > 0.0 && ladder.is_before(foot, climber.radius, 0.0) {
      climb = LadderClimb::ClimbingUp;
    }

    if Self::is_stepping_off(ladder, climber) {
      climb = Self::depart(climber);
    }

    if ladder.get_distance_from_lower(foot) - climber.radius < Self::END_DISTANCE {
      climb = LadderClimb::NearLower;
    }

    let is_held: bool = ladder.get_way_to_axis(foot).length() - climber.radius <= Self::OUT_DISTANCE
      && ladder.get_distance_to_upper(foot) >= -climber.radius;

    is_held.then_some(climb)
  }

  /// Returns the stage after `seconds` of stepping off from `from`, or `None` near an end or once far or long enough
  /// off (`UpdateDepart`).
  fn update_departing(
    ladder: &MovementLadder,
    climber: &LadderClimber,
    from: Vec3,
    seconds: f32,
  ) -> Option<LadderClimb> {
    let is_off: bool = Self::find_near_end(ladder, climber).is_some()
      || (climber.foot - from).length() > Self::DEPART_DISTANCE
      || seconds > Self::DEPART_SECONDS;

    (!is_off).then_some(LadderClimb::Departing { from, seconds })
  }

  /// Returns the stage of stepping off from the place of `climber`.
  fn depart(climber: &LadderClimber) -> LadderClimb {
    LadderClimb::Departing {
      from: climber.foot,
      seconds: 0.0,
    }
  }

  /// Returns the stage for the end of `ladder` nearer to `climber`, or `None` when that is out of reach.
  fn find_near_end(ladder: &MovementLadder, climber: &LadderClimber) -> Option<LadderClimb> {
    let reach: f32 = Self::NEAR_DISTANCE + climber.radius;
    let lower: f32 = (ladder.get_lower_point() - climber.foot).length();
    let upper: f32 = (ladder.get_upper_point() - climber.foot).length();

    if lower < upper {
      (lower < reach).then_some(LadderClimb::NearLower)
    } else {
      (upper < reach).then_some(LadderClimb::NearUpper)
    }
  }
}
