use std::fmt::{Display, Formatter, Result as FormatResult};

use xrf_ltx::Section;

/// Three numbers of a config section, written as a definition's field takes them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ConfigVector([f32; 3]);

impl ConfigVector {
  /// Reads `key` of `section`; `None` where it is missing or no three numbers.
  pub(crate) fn read(section: &Section, key: &str) -> Option<Self> {
    let numbers: Vec<f32> = section
      .get(key)?
      .split(',')
      .map(|number| number.trim().parse().ok())
      .collect::<Option<_>>()?;

    <[f32; 3]>::try_from(numbers).ok().map(Self)
  }

  pub(crate) fn get(self) -> [f32; 3] {
    self.0
  }

  pub(crate) fn is_zero(self) -> bool {
    self == Self::default()
  }
}

impl Display for ConfigVector {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    let Self([x, y, z]) = self;

    write!(formatter, "{x}, {y}, {z}")
  }
}
