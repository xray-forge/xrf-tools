use std::ffi::OsString;
use std::ops::Deref;
use std::path::PathBuf;

use crate::env_flag::EnvFlag;
use crate::env_flag_value::EnvFlagValue;

/// Variable read as a path.
#[derive(Clone, Copy, Debug)]
pub struct PathFlag(EnvFlag);

impl PathFlag {
  /// Declares a path variable. A flag whose value is not a path fails to compile.
  pub const fn new(flag: EnvFlag) -> Self {
    assert!(
      matches!(flag.value, EnvFlagValue::Path),
      "a path flag takes a path's value"
    );

    Self(flag)
  }

  /// Returns the trimmed path, or `None` when unset or empty; a path that is not Unicode is returned exactly as set.
  pub fn read_path(&self) -> Option<PathBuf> {
    let raw: OsString = std::env::var_os(self.0.name)?;

    match raw.to_str() {
      Some(text) => EnvFlagValue::parse_text(text).map(PathBuf::from),
      None => Some(PathBuf::from(raw)),
    }
  }

  pub const fn get_flag(&self) -> &EnvFlag {
    &self.0
  }
}

impl Deref for PathFlag {
  type Target = EnvFlag;

  fn deref(&self) -> &EnvFlag {
    &self.0
  }
}
