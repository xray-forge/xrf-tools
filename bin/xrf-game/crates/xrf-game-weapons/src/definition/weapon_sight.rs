use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_sight_zoom::WeaponSightZoom;

/// Sight that a firearm is aimed through: its own, or a scope fitted in it.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponSight {
  /// Factor by which things look larger than without the sight. One that zooms magnifies so at most.
  #[field(min = 1)]
  pub magnification: f32,
  /// Zoom of a sight whose magnification the holder changes. Without one it is fixed.
  pub zoom: Option<WeaponSightZoom>,
}

impl WeaponSight {
  /// Returns the number of steps the sight zooms out by, 0 for a fixed one.
  pub fn get_zoom_steps(&self) -> u8 {
    self.zoom.map_or(0, |zoom| zoom.steps)
  }

  /// Returns the magnification after `steps_out` steps from the most, and the least past the last step.
  ///
  /// Each step changes the size of what is seen by the same share.
  pub fn get_magnification(&self, steps_out: u8) -> f32 {
    let Some(WeaponSightZoom {
      least_magnification,
      steps,
    }) = self.zoom
    else {
      return self.magnification;
    };
    let share: f32 = f32::from(steps_out.min(steps)) / f32::from(steps);

    self.magnification * (least_magnification / self.magnification).powf(share)
  }
}
