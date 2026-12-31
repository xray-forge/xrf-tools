use xrf_game_serialization::StateSerialize;

/// Dispersion of a holder's shots: the eased value of the crosshair, and the holder's own share.
///
/// The eased value moves linearly from where it stood when its target last changed, over the weapon's inertion in
/// seconds for each radian of the change, as X-Ray's `CFireDispertionController`. It is eased only for a holder
/// with its own view, and unused for any other. A shot adds the holder's share to the weapon's dispersion without easing
/// (`CWeapon::GetFireDispersion`).
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WeaponDispersion {
  /// Start and target of the easing, in radians.
  pub start: f32,
  pub end: f32,
  /// Time of the last target change, in microseconds of the weapons clock.
  pub started: u64,
  /// Current eased value, in radians.
  pub current: f32,
  /// Holder's share as the last step measured it, in radians (`GetWeaponAccuracy`).
  pub holder: f32,
}

impl WeaponDispersion {
  /// Greatest difference at which a new target counts as unchanged (`EPS` of `fsimilar`).
  const SIMILAR: f32 = 0.00001;

  /// Eases toward `target` at `inertion` seconds a radian and moves to the value at `now` (`SetDispertion` and
  /// `Update`).
  ///
  /// A changed target starts a new easing from the current value. The first target is taken at once.
  pub fn ease(&mut self, target: f32, now: u64, inertion: f32) {
    if (target - self.end).abs() > Self::SIMILAR {
      self.start = if self.start.abs() <= Self::SIMILAR {
        target
      } else {
        self.current
      };
      self.end = target;
      self.started = now;
    }

    let length: f32 = inertion * (self.end - self.start).abs();
    let elapsed: f32 = now.saturating_sub(self.started) as f32 / 1_000_000.0;

    self.current = if length <= 0.0 || elapsed >= length {
      self.end
    } else {
      self.start + (self.end - self.start) * (elapsed / length)
    };
  }
}
