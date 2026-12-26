use serde::Serialize;

use crate::env_flag_kind::EnvFlagKind;

/// State of a variable in a running binary.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvFlagReading {
  pub name: &'static str,
  pub kind: EnvFlagKind,
  /// Effect of the variable, in one sentence.
  pub description: &'static str,
  /// Default, applied when the variable is unset or invalid.
  pub default: &'static str,
  /// Value as set; `None` when unset or blank.
  pub value: Option<String>,
  /// Value in use, in the table's spelling; `None` when unset or invalid, so the default applies.
  pub applied: Option<String>,
}

impl EnvFlagReading {
  pub fn is_set(&self) -> bool {
    self.value.is_some()
  }

  /// Returns whether the variable is set to an invalid value.
  pub fn is_refused(&self) -> bool {
    self.value.is_some() && self.applied.is_none()
  }
}
