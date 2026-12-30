use xrf_game_state::GameHandFrame;
use xrf_game_weapons::ActiveSight;

/// Way of the player's eye to the sight aimed through, which magnifies the drawn view as the weapon rises.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameSightView {
  /// Way to the sight, from 0 for the eye off it to 1. It covers the whole way in the time the hands take.
  raised: f32,
  /// Sight last aimed through, which the eye leaves when the player lowers it.
  sight: Option<ActiveSight>,
  /// Magnification on its way to that of the sight's zoom step.
  magnification: f32,
}

impl GameSightView {
  /// Seconds in which the magnification covers about 0.6 of the way to that of another zoom step or sight.
  const ZOOM_TIME: f32 = 0.06;

  /// Moves the eye `seconds` further, toward the sight of `hand` while it aims, else away from the last one.
  pub(crate) fn advance(&mut self, hand: Option<&GameHandFrame>, seconds: f32) {
    let aimed: Option<&ActiveSight> = hand
      .filter(|hand| hand.hand.is_aiming)
      .and_then(|hand| hand.sight.as_ref());

    if let Some(aimed) = aimed {
      self.sight = Some(*aimed);
    }

    let Some(sight) = &self.sight else {
      return;
    };
    let step: f32 = if sight.raise_time > 0.0 {
      seconds / sight.raise_time
    } else {
      1.0
    };

    if self.raised == 0.0 {
      self.magnification = sight.magnification;
    }

    self.raised = (self.raised + if aimed.is_some() { step } else { -step }).clamp(0.0, 1.0);
    self.magnification += (sight.magnification - self.magnification) * (1.0 - (-seconds / Self::ZOOM_TIME).exp());

    if self.raised == 0.0 && aimed.is_none() {
      *self = Self::default();
    }
  }

  /// Returns how many times larger the view shows things, 1 without a sight.
  pub(crate) fn get_magnification(&self) -> f32 {
    if self.sight.is_none() {
      return 1.0;
    }

    // Eased at both ends, in equal shares of size.
    self
      .magnification
      .powf(self.raised * self.raised * (3.0 - 2.0 * self.raised))
  }
}
