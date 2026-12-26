/// Clamps received values to their described bounds, for the code the `SettingSchema` derive generates in other crates.
pub struct SettingBounds;

impl SettingBounds {
  /// Clamps a number and rounds it when `is_integer`; NaN becomes `min`.
  pub fn hold_number(value: f32, min: f32, max: f32, is_integer: bool) -> f32 {
    if value.is_nan() {
      return min;
    }

    let held: f32 = value.clamp(min, max);

    if is_integer { held.round() } else { held }
  }

  /// Clamps each number of an array.
  pub fn hold_numbers(values: &mut [f32], min: f32, max: f32) {
    for value in values.iter_mut() {
      *value = Self::hold_number(*value, min, max, false);
    }
  }

  /// Cuts a list to `most` numbers and clamps each. A list that is too short stays short, as nothing gives the missing
  /// numbers.
  pub fn hold_list(list: &mut Vec<f32>, min: f32, max: f32, most: usize) {
    list.truncate(most);

    Self::hold_numbers(list, min, max);
  }
}
