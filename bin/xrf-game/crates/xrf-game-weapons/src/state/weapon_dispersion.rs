use xrf_game_objects::{StateDigest, StateHasher};

/// The player's dispersion: the crosshair's, easing toward what the weapon and its holder give as
/// `CFireDispertionController` eases it, from where it stood when the target last changed, linearly, over the weapon's
/// inertion seconds a radian of the change; and the holder's own share, which a shot adds to the weapon's at once
/// (`CWeapon::GetFireDispersion`), never eased.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeaponDispersion {
  /// Radians it eased from, and toward.
  pub start: f32,
  pub end: f32,
  /// Microseconds of the weapons clock the target last changed at.
  pub started: u64,
  /// Radians it stands at.
  pub current: f32,
  /// Radians the holder adds, as the last step measured it (`GetWeaponAccuracy`).
  pub holder: f32,
}

impl WeaponDispersion {
  /// How near a new target must be to the last to count as unchanged, `fsimilar`'s `EPS`.
  const SIMILAR: f32 = 0.00001;

  /// `SetDispertion` then `Update`: a new `target` eases on from where it stands (from the target itself the first
  /// time), and the dispersion moves to where `now` puts it on the way at `inertion` seconds a radian.
  pub fn ease(&mut self, target: f32, (now, inertion): (u64, f32)) {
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

impl StateDigest for WeaponDispersion {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      start,
      end,
      started,
      current,
      holder,
    } = self;

    start.digest(hasher);
    end.digest(hasher);
    started.digest(hasher);
    current.digest(hasher);
    holder.digest(hasher);
  }
}
