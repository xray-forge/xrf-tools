use serde::Serialize;

use crate::setting_choice::SettingChoice;
use crate::setting_number::SettingNumber;

/// Kind of value a setting takes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SettingKind {
  /// On or off.
  Flag,
  /// A number between bounds.
  Number(SettingNumber),
  /// One of `values`.
  Choice { values: Vec<SettingChoice> },
  /// One of the values a host lists at run time under the name `list`, such as the machine's GPUs or the key names.
  Supplied { list: String },
  /// A list of `least` to `most` numbers, each between bounds; the two are equal for a fixed count, such as a colour's
  /// channels.
  List {
    /// Lower bound of each number.
    min: f32,
    /// Upper bound of each number.
    max: f32,
    /// Fewest numbers in the list.
    least: u32,
    /// Most numbers in the list.
    most: u32,
  },
}
