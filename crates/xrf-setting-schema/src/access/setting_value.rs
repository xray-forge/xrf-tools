/// The value one of the settings holds, as its kind takes it: what an editor of the settings reads and writes in place
/// of the value's text. None, an optional setting unset, is no value: it is `Option::None` beside one.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
  /// On or off.
  Flag(bool),
  /// A whole number, as a setting held in a whole type takes it.
  Whole(i64),
  /// A fraction, as a setting held in a fractional type takes it.
  Fraction(f32),
  /// One of a choice's values, as it serializes (`pbrNeutral`).
  Choice(String),
  /// A list of numbers, a colour's channels or the sun's cascades' widths.
  List(Vec<f32>),
}
