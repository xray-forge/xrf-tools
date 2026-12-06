use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::event::movement_step::MovementStep;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_pace::WalkPace;

/// Ground distance walked since the last footstep, emitting a step every stride of the current pace. Counted every
/// tick, so no step is lost or doubled. X-Ray times steps by the leg animation (`CStepManager`); without actor
/// animations the pace stride stands in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkStrides {
  /// Feet on the ground at the last tick; `None` in the air or flying.
  feet: Option<Vec3>,
  /// Ground distance since the last step.
  walked: f32,
}

impl StateDigest for WalkStrides {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { feet, walked } = self;

    feet.digest(hasher);
    walked.digest(hasher);
  }
}

impl WalkStrides {
  /// Speed below which the feet count as standing, so physics settling makes no step.
  const STANDING_SPEED: f32 = 0.2;

  /// Returns the step `footing` completes, if any; `None` while flying, airborne or standing.
  pub fn take(&mut self, footing: Option<&MovementFooting>) -> Option<MovementStep> {
    let Some(footing) = footing else {
      *self = Self::default();

      return None;
    };
    let Some(ground) = footing.ground_material else {
      self.feet = None;

      return None;
    };
    let previous: Option<Vec3> = self.feet.replace(footing.feet);

    if footing.speed < Self::STANDING_SPEED {
      return None;
    }

    if let Some(previous) = previous {
      self.walked += (footing.feet - previous).with_y(0.0).length();
    }

    let stride: f32 = Self::get_stride(footing.pace);

    if self.walked < stride {
      return None;
    }

    self.walked -= stride;

    Some(MovementStep {
      feet: footing.feet,
      material: footing.passable_material.unwrap_or(ground),
      pace: footing.pace,
    })
  }

  /// Returns the stride length at `pace`.
  pub const fn get_stride(pace: WalkPace) -> f32 {
    match pace {
      WalkPace::Walk => 0.65,
      WalkPace::Run => 1.0,
      WalkPace::Sprint => 1.6,
      WalkPace::Crouch => 0.5,
    }
  }
}
