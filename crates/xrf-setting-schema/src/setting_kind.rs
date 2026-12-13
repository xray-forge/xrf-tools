use serde::Serialize;

use crate::setting_number::SettingNumber;

/// What kind of value one of the settings takes, which an editor of them offers and holds a stored value to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SettingKind {
  /// On or off.
  Flag,
  /// A number between bounds.
  Number(SettingNumber),
  /// One of a set of values, as each serializes.
  Choice { values: Vec<String> },
  /// One of the values a host lists at run time under `list`, as each serializes: the machine's GPUs, the key names,
  /// which no description can know ahead.
  Supplied { list: String },
  /// A list of numbers, each between bounds, from the fewest to the most it holds: the sun's cascades' widths, a rate
  /// for each cascade, or the three channels of a colour, which hold their count.
  List {
    /// The least each number may be.
    min: f32,
    /// The most each number may be.
    max: f32,
    /// The fewest numbers the list holds.
    least: u32,
    /// The most numbers the list holds.
    most: u32,
  },
}
