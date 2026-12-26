use xrf_error::{XrfError, XrfResult};
use xrf_ini::IniSection;
use xrf_math::{Vector2d, Vector3d};

/// Formats and parses values as the editor's `CInifile` does: floats with `%f`, `w_u32` with `%d`, and a space after
/// every comma outside quotes (`_decorate`).
///
/// Not every saved number is an `f32` printed with `%f` (`labx8.level`'s camera stands at `-80.052984`), so a parsed
/// value is close to the text, not equal. A file writes back byte for byte through the text its `IniFile` keeps.
pub struct EditableLevelValue;

impl EditableLevelValue {
  /// Formats a float as `%f` does: six decimals, no exponent.
  pub fn format_f32(value: f32) -> String {
    format!("{value:.6}")
  }

  /// Rounds a float to the value it reads back as once saved with [`Self::format_f32`], with negative zero as zero.
  ///
  /// A transform decomposed from a compiled matrix is a few ULPs off the editor's angles. Rounded this way, it composes
  /// into the same bits as the scene's text.
  pub fn round_as_saved(value: f32) -> f32 {
    let saved: f32 = Self::format_f32(value).parse::<f32>().unwrap_or(value);

    if saved == 0.0 { 0.0 } else { saved }
  }

  /// Returns the saved values nearest `value`: itself rounded, then one and two steps either way. A step is the coarser
  /// of the `%f` grid and the float's own, and a recovered value can round a step off its saved one.
  pub fn get_saved_neighbours(value: f32) -> [f32; 5] {
    let step: f32 = (value.next_up() - value).max(1e-6);

    [0.0, 1.0, -1.0, 2.0, -2.0].map(|steps: f32| Self::round_as_saved(value + steps * step))
  }

  /// Rounds each component as [`Self::round_as_saved`] does.
  pub fn round_vector3_as_saved(value: &Vector3d) -> Vector3d {
    Vector3d::new(
      Self::round_as_saved(value.x),
      Self::round_as_saved(value.y),
      Self::round_as_saved(value.z),
    )
  }

  /// Formats a vector as `x, y`.
  pub fn format_vector2(value: &Vector2d) -> String {
    format!("{}, {}", Self::format_f32(value.x), Self::format_f32(value.y))
  }

  /// Formats a vector as `x, y, z`.
  pub fn format_vector3(value: &Vector3d) -> String {
    format!(
      "{}, {}, {}",
      Self::format_f32(value.x),
      Self::format_f32(value.y),
      Self::format_f32(value.z)
    )
  }

  /// Formats an unsigned integer through `%d`, as `w_u32` does, so one past `i32::MAX` prints negative, as
  /// uninitialised flag bits in GSC's sound sources do.
  pub fn format_u32(value: u32) -> String {
    value.cast_signed().to_string()
  }

  /// Reads a `w_u32` field as `r_u32` does (`u32(atoi(...))`), taking a negative number as the same bits.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when the field is missing or not a 32-bit integer.
  pub fn read_u32(section: &IniSection, key: &str) -> XrfResult<u32> {
    let value: &str = section.get_required(key)?;

    value
      .parse::<i32>()
      .map(i32::cast_unsigned)
      .or_else(|_| value.parse::<u32>())
      .map_err(|_| {
        XrfError::invalid(format!(
          "Field [{}] {key} = '{value}' is not a 32-bit integer",
          section.get_name()
        ))
      })
  }

  /// Formats a flag as `on` or `off`, as `w_bool` does.
  pub fn format_bool(value: bool) -> &'static str {
    if value { "on" } else { "off" }
  }

  /// Reads a flag as `r_bool` does: `on`, `yes`, `true` or `1` in any case is set, anything else is clear.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when the field is missing.
  pub fn read_bool(section: &IniSection, key: &str) -> XrfResult<bool> {
    let value: String = section.get_required(key)?.to_lowercase();

    Ok(matches!(value.as_str(), "on" | "yes" | "true" | "1"))
  }

  /// Reads a field of two comma-separated floats.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when the field is missing or not exactly two floats.
  pub fn read_vector2(section: &IniSection, key: &str) -> XrfResult<Vector2d> {
    Ok(Vector2d::from(Self::read_floats::<2>(section, key)?))
  }

  /// Formats a string in quotes: `"text"`.
  pub fn format_quoted(value: &str) -> String {
    format!("\"{value}\"")
  }

  /// Reads a field of three comma-separated floats.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when the field is missing or not exactly three floats.
  pub fn read_vector3(section: &IniSection, key: &str) -> XrfResult<Vector3d> {
    let [x, y, z] = Self::read_floats::<3>(section, key)?;

    Ok(Vector3d { x, y, z })
  }

  /// Reads a quoted string field, without its quotes.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when the field is missing or not one quoted string.
  pub fn read_quoted<'a>(section: &'a IniSection, key: &str) -> XrfResult<&'a str> {
    let value: &str = section.get_required(key)?;

    value
      .strip_prefix('"')
      .and_then(|value| value.strip_suffix('"'))
      .filter(|value| !value.contains('"'))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Field [{}] {key} = '{value}' is not one quoted string",
          section.get_name()
        ))
      })
  }

  /// Reads a field of exactly `N` comma-separated floats.
  fn read_floats<const N: usize>(section: &IniSection, key: &str) -> XrfResult<[f32; N]> {
    let value: &str = section.get_required(key)?;

    value
      .split(',')
      .map(|component| component.trim().parse::<f32>().ok())
      .collect::<Option<Vec<f32>>>()
      .and_then(|components| <[f32; N]>::try_from(components).ok())
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Field [{}] {key} = '{value}' is not {N} floats",
          section.get_name()
        ))
      })
  }
}
