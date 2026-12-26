use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

/// Reason keys name no setting, or a setting does not take a value. A refused write changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingRefusal {
  /// The group reached holds no setting or group named `key`.
  Unknown { key: String },
  /// The keys stop at a group, which has no value.
  Group,
  /// The keys continue with `key` past a setting.
  PastValue { key: String },
  /// `None` was given to a setting that is always set.
  NotOptional,
  /// The value is of the wrong kind; the setting takes `expected`.
  Kind { expected: &'static str },
  /// `value` is not one of the choices.
  Choice { value: String },
  /// The setting takes whole numbers, and `value` is not one.
  NotWhole { value: f32 },
  /// The whole number `value` does not fit the setting's type.
  Range { value: i64 },
  /// The setting holds `length` numbers, and `given` arrived.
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
