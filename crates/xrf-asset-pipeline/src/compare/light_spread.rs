use std::fmt::{Display, Formatter, Result as FmtResult};

/// How far apart two compiles' light lies at the points it was sampled, in steps of 255: how many points lie within
/// each bound of [`Self::BOUNDS`], and the farthest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LightSpread {
  /// The points within each bound of [`Self::BOUNDS`], each counted at the first that holds it.
  counts: [usize; Self::BOUNDS.len()],
  worst: u8,
}

impl LightSpread {
  /// The bounds counted, in steps of 255: the same stored value, then a step and its doublings.
  const BOUNDS: [u8; 8] = [0, 1, 2, 4, 8, 16, 32, u8::MAX];

  /// The bounds a description names, past the same value.
  const NAMED: [u8; 3] = [2, 8, 32];

  /// Counts a point `steps` apart.
  pub(crate) fn add(&mut self, steps: u8) {
    let bound: usize = Self::BOUNDS
      .iter()
      .position(|bound| steps <= *bound)
      .unwrap_or(Self::BOUNDS.len() - 1);

    self.counts[bound] += 1;
    self.worst = self.worst.max(steps);
  }

  /// How many points were counted.
  pub(crate) fn get_count(&self) -> usize {
    self.counts.iter().sum()
  }

  /// How many points lie within `steps` of 255, a bound of [`Self::BOUNDS`].
  pub(crate) fn get_within(&self, steps: u8) -> usize {
    Self::BOUNDS
      .iter()
      .zip(self.counts)
      .take_while(|(bound, _)| **bound <= steps)
      .map(|(_, count)| count)
      .sum()
  }

  /// The percentage of points within `steps`, rounded down to a tenth, so only every point is named 100%.
  fn get_share(&self, steps: u8) -> f64 {
    (self.get_within(steps) * 1000 / self.get_count().max(1)) as f64 / 10.0
  }
}

impl Display for LightSpread {
  /// `the same at 81.2% of 1200 points, within 2 steps of 255 at 97.0%, 8 at 99.1%, 32 at 99.9%, the worst 203 apart`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(
      formatter,
      "the same at {:.1}% of {} points",
      self.get_share(0),
      self.get_count()
    )?;

    for (index, steps) in Self::NAMED.into_iter().enumerate() {
      match index {
        0 => write!(
          formatter,
          ", within {steps} steps of 255 at {:.1}%",
          self.get_share(steps)
        )?,
        _ => write!(formatter, ", {steps} at {:.1}%", self.get_share(steps))?,
      }
    }

    write!(formatter, ", the worst {} apart", self.worst)
  }
}
