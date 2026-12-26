use std::ops::Deref;

use crate::env_flag::EnvFlag;
use crate::env_flag_value::EnvFlagValue;

/// Variable read as one of a set of names.
#[derive(Clone, Copy, Debug)]
pub struct ChoiceFlag {
  flag: EnvFlag,
  names: &'static [&'static str],
}

impl ChoiceFlag {
  /// Declares a choice variable. A flag whose value is not a choice fails to compile.
  pub const fn new(flag: EnvFlag) -> Self {
    let EnvFlagValue::Choice(names) = flag.value else {
      panic!("a choice flag takes a choice's value");
    };

    Self { flag, names }
  }

  /// Returns the chosen name in the table's spelling, or `None` when unset or invalid; an invalid value is logged as a
  /// warning.
  pub fn read_choice(&self) -> Option<&'static str> {
    self.flag.read_as(|raw| EnvFlagValue::parse_choice(self.names, raw))
  }

  pub const fn get_flag(&self) -> &EnvFlag {
    &self.flag
  }
}

impl Deref for ChoiceFlag {
  type Target = EnvFlag;

  fn deref(&self) -> &EnvFlag {
    &self.flag
  }
}
