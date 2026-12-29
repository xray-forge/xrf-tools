use std::fmt::{Display, Formatter, Result as FormatResult};

use crate::import::config_section::ConfigSection;

/// Three numbers of a config section, displayed as a definition writes them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ConfigVector([f32; 3]);

impl ConfigVector {
  /// Reads `key` of `section`, or returns `None` when it is missing or not three numbers.
  pub(crate) fn read(section: ConfigSection<'_>, key: &str) -> Option<Self> {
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
}

impl Display for ConfigVector {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    let Self([x, y, z]) = self;

    write!(formatter, "{x}, {y}, {z}")
  }
}
