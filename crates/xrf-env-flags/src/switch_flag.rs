use std::ops::Deref;

use crate::env_flag::EnvFlag;
use crate::env_flag_value::EnvFlagValue;

/// Variable read as on or off.
#[derive(Clone, Copy, Debug)]
pub struct SwitchFlag(EnvFlag);

impl SwitchFlag {
  /// Declares a switch variable. A flag whose value is not a switch fails to compile.
  pub const fn new(flag: EnvFlag) -> Self {
    assert!(
      matches!(flag.value, EnvFlagValue::Switch),
      "a switch flag takes a switch's value"
    );

    Self(flag)
  }

  /// Returns the switch's state, or `None` when unset or invalid; an invalid value is logged as a warning.
  pub fn read_switch(&self) -> Option<bool> {
    self.0.read_as(EnvFlagValue::parse_switch)
  }

  pub const fn get_flag(&self) -> &EnvFlag {
    &self.0
  }
}

impl Deref for SwitchFlag {
  type Target = EnvFlag;

  fn deref(&self) -> &EnvFlag {
    &self.0
  }
}
