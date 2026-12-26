/// Typed value of a setting. An unset optional setting is `Option::None` around it.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
  /// On or off.
  Flag(bool),
  /// A whole number, from a setting of an integer type.
  Whole(i64),
  /// A fraction, from a setting of a floating-point type.
  Fraction(f32),
  /// A choice as it serializes, such as `pbrNeutral`.
  Choice(String),
  /// A list of numbers, such as a colour's channels.
  List(Vec<f32>),
}
