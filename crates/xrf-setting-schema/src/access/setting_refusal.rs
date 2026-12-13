use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

/// Why keys name no setting, or a value is not one the setting they name takes. Nothing is changed by a write refused.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingRefusal {
  /// The group the keys reach holds no setting or group named `key`.
  Unknown { key: String },
  /// The keys stop at a group, which holds settings rather than a value.
  Group,
  /// The keys go on through `key` past a setting, which holds a value rather than settings.
  PastValue { key: String },
  /// None was given to a setting that is always set.
  NotOptional,
  /// The value is of another kind than the setting's, which takes `expected`.
  Kind { expected: &'static str },
  /// The choice `value` is none of the setting's values.
  Choice { value: String },
  /// The setting takes whole numbers, and `value` is a fraction.
  NotWhole { value: f32 },
  /// The whole number `value` is past what the setting's type holds.
  Range { value: i64 },
  /// The setting holds `length` numbers, and `given` were given.
  Length { length: usize, given: usize },
}

impl Display for SettingRefusal {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    match self {
      Self::Unknown { key } => write!(formatter, "the settings hold no '{key}' there"),
      Self::Group => write!(formatter, "it names a group, not one value: name one of its fields"),
      Self::PastValue { key } => write!(formatter, "'{key}' goes on past a setting, which holds no group"),
      Self::NotOptional => write!(formatter, "it is always set, so none is no value it takes"),
      Self::Kind { expected } => write!(formatter, "it takes {expected}"),
      Self::Choice { value } => write!(formatter, "'{value}' is none of its choices"),
      Self::NotWhole { value } => write!(formatter, "'{value}' is no whole number"),
      Self::Range { value } => write!(formatter, "'{value}' is past what it holds"),
      Self::Length { length, given } => write!(formatter, "it holds {length} numbers, not {given}"),
    }
  }
}

impl Error for SettingRefusal {}
