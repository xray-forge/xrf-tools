use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};
use std::ops::RangeInclusive;

use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionLoader, DefinitionType};
use xrf_math::glam::Vec3;

use crate::intent::movement_heading::MovementHeading;

/// Space where a strike hits, by distance and by the angles from where the striker faces or aims, as in X-Ray's
/// `SAAParam::foh`. A creature that strikes with its body measures it from its feet to its target's, and one that
/// strikes with a weapon from its eye.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct StrikeReach {
  /// Greatest distance to the target.
  #[field(min = 0, unit = "metres")]
  pub distance: f32,
  /// Smallest sideways angle, positive to the left and negative to the right; without it, a quarter turn to the right.
  #[field(unit = "radians")]
  pub min_yaw: Option<f32>,
  /// Largest sideways angle, positive to the left and negative to the right; without it, a quarter turn to the left.
  #[field(unit = "radians")]
  pub max_yaw: Option<f32>,
  /// Smallest vertical angle, positive up and negative down; without it, straight down.
  #[field(unit = "radians")]
  pub min_pitch: Option<f32>,
  /// Largest vertical angle, positive up and negative down; without it, straight up.
  #[field(unit = "radians")]
  pub max_pitch: Option<f32>,
}

impl StrikeReach {
  /// Creates the reach of a leaping body: up to `distance`, and 30 degrees to each side, up and down
  /// (`CControlJump::hit_test`).
  pub fn of_jump(distance: f32) -> Self {
    Self {
      distance,
      min_yaw: Some(-FRAC_PI_6),
      max_yaw: Some(FRAC_PI_6),
      min_pitch: Some(-FRAC_PI_6),
      max_pitch: Some(FRAC_PI_6),
    }
  }

  /// Returns the range of sideways angles, left positive.
  pub fn get_yaw(&self) -> RangeInclusive<f32> {
    self.min_yaw.unwrap_or(-FRAC_PI_2)..=self.max_yaw.unwrap_or(FRAC_PI_2)
  }

  /// Returns the range of vertical angles, up positive.
  pub fn get_pitch(&self) -> RangeInclusive<f32> {
    self.min_pitch.unwrap_or(-FRAC_PI_2)..=self.max_pitch.unwrap_or(FRAC_PI_2)
  }

  /// Returns whether a striker facing `heading` reaches a target `offset` metres from it.
  pub fn covers(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let angles: MovementHeading = MovementHeading::of(heading.get_rotation().inverse() * offset);

    offset.length() <= self.distance
      && self.get_yaw().contains(&-angles.yaw)
      && self.get_pitch().contains(&-angles.pitch)
  }

  /// Reports a failure of definition `name` of `T`, whose field `path` this is, for each range of angles whose greatest
  /// is below its least.
  pub fn check<T: DefinitionType>(&self, loader: &mut DefinitionLoader, name: &str, path: &str) {
    for (field, range) in [("max_yaw", self.get_yaw()), ("max_pitch", self.get_pitch())] {
      if range.is_empty() {
        loader.push_failure::<T>(
          name,
          &format!("{path}.{field}"),
          "is below the least, so the strike reaches nothing",
        );
      }
    }
  }
}
