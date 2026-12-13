/// How a received setting is held to the bounds its schema describes, for the code `SettingSchema`'s derive generates in
/// other crates: the same rule an editor of the settings holds a stored value to.
pub struct SettingBounds;

impl SettingBounds {
  /// A number held between its bounds, and whole where it takes whole values; one that is not a number is the least.
  pub fn hold_number(value: f32, min: f32, max: f32, is_integer: bool) -> f32 {
    if value.is_nan() {
      return min;
    }

    let held: f32 = value.clamp(min, max);

    if is_integer { held.round() } else { held }
  }

  /// Numbers each held between their bounds, as an array of them is.
  pub fn hold_numbers(values: &mut [f32], min: f32, max: f32) {
    for value in values.iter_mut() {
      *value = Self::hold_number(*value, min, max, false);
    }
  }

  /// A list cut to the most it holds, each number held between its bounds. One shorter than the fewest it holds is left
  /// so, as nothing says what the numbers it lacks would be.
  pub fn hold_list(list: &mut Vec<f32>, min: f32, max: f32, most: usize) {
    list.truncate(most);

    Self::hold_numbers(list, min, max);
  }
}
