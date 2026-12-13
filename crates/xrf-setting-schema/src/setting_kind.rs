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
  /// A list of positive numbers, each between bounds, as many as the most given: the sun's cascades' widths, a rate
  /// for each cascade.
  List {
    /// The least each number may be.
    min: f32,
    /// The most each number may be.
    max: f32,
    /// The most numbers the list holds.
    most: u32,
  },
}
