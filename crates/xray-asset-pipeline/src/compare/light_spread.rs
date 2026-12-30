use std::fmt::{Display, Formatter, Result as FmtResult};

/// Distribution of the light differences between two compiles, in steps of 255: the number of points within each of
/// [`Self::BOUNDS`], and the largest difference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LightSpread {
  /// Number of points per bound, each point counted at the smallest bound that covers it.
  counts: [usize; Self::BOUNDS.len()],
  worst: u8,
}

impl LightSpread {
  /// Bounds in steps of 255: the same value, then one step and its doublings.
  const BOUNDS: [u8; 8] = [0, 1, 2, 4, 8, 16, 32, u8::MAX];

  /// Bounds that a description names, beside the same value.
  const NAMED: [u8; 3] = [2, 8, 32];

  /// Counts a point with a difference of `steps`.
  pub(crate) fn add(&mut self, steps: u8) {
    let bound: usize = Self::BOUNDS
      .iter()
      .position(|bound| steps <= *bound)
      .unwrap_or(Self::BOUNDS.len() - 1);

    self.counts[bound] += 1;
    self.worst = self.worst.max(steps);
  }

  /// Returns the number of points counted.
  pub(crate) fn get_count(&self) -> usize {
    self.counts.iter().sum()
  }

  /// Returns the number of points within `steps` of 255, which must be one of [`Self::BOUNDS`].
  pub(crate) fn get_within(&self, steps: u8) -> usize {
    Self::BOUNDS
      .iter()
      .zip(self.counts)
      .take_while(|(bound, _)| **bound <= steps)
      .map(|(_, count)| count)
      .sum()
  }

  /// Returns the percentage of points within `steps`, rounded down to a tenth, so that only all points give 100%.
  fn get_share(&self, steps: u8) -> f64 {
    (self.get_within(steps) * 1000 / self.get_count().max(1)) as f64 / 10.0
  }
}

impl Display for LightSpread {
  /// Writes `the same at 81.2% of 1200 points, within 2 steps of 255 at 97.0%, 8 at 99.1%, 32 at 99.9%, the worst 203
  /// apart`.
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
