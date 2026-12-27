use crate::access::setting_entry::SettingEntry;
use crate::access::setting_value::SettingValue;
use crate::setting_choice::SettingChoice;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;
use crate::setting_schema::SettingSchema;

/// Setting values as text in a config file or a console, read by the setting's described kind.
///
/// A flag is written as in LTX, a choice in snake case (`pbr_neutral`, with the stored `pbrNeutral` also read), a
/// supplied choice as its word, a list with commas, and an unset setting as `none`.
pub struct SettingWords;

impl SettingWords {
  /// Text of an unset optional setting.
  pub const UNSET: &'static str = "none";

  /// Parses `text` as a value of `field`, with a choice as it is stored and `300.0` accepted for a whole number.
  ///
  /// `none`, in any case, gives `None` when the field may be unset; otherwise it can be a choice's own value.
  ///
  /// # Errors
  ///
  /// Returns an error when `text` is not of the field's kind. A value of the right kind that the setting does not take,
  /// such as an unknown choice, a wrong list length or `1.5` for a whole number, parses here and is refused on writing.
  pub fn parse(field: &SettingField, text: &str) -> Result<Option<SettingValue>, String> {
    let text: &str = text.trim();

    if field.none.is_some() && text.eq_ignore_ascii_case(Self::UNSET) {
      return Ok(None);
    }

    let value: SettingValue = match &field.kind {
      SettingKind::Flag => SettingValue::Flag(Self::parse_flag(text)?),
      SettingKind::Number(number) if number.is_integer => match text.parse::<i64>() {
        Ok(value) => SettingValue::Whole(value),
        Err(_) => SettingValue::Fraction(Self::parse_fraction(text)?),
      },
      SettingKind::Number(_) => SettingValue::Fraction(Self::parse_fraction(text)?),
      SettingKind::Choice { values } => SettingValue::Choice(Self::parse_choice(values, text)),
      SettingKind::Supplied { .. } => SettingValue::Choice(text.to_owned()),
      SettingKind::List { .. } => SettingValue::List(
        text
          .split(',')
          .map(str::trim)
          .filter(|item| !item.is_empty())
          .map(Self::parse_fraction)
          .collect::<Result<Vec<f32>, String>>()?,
      ),
    };

    Ok(Some(value))
  }

  /// Writes a value of `kind` as text, with `none` for `None`.
  pub fn format(kind: &SettingKind, value: Option<&SettingValue>) -> String {
    match (kind, value) {
      (_, None) => String::from(Self::UNSET),
      (_, Some(SettingValue::Flag(is_on))) => is_on.to_string(),
      (_, Some(SettingValue::Whole(value))) => value.to_string(),
      (_, Some(SettingValue::Fraction(value))) => Self::format_fraction(*value),
      (SettingKind::Choice { .. }, Some(SettingValue::Choice(value))) => Self::format_choice(value),
      (_, Some(SettingValue::Choice(word))) => word.clone(),
      (_, Some(SettingValue::List(values))) => values
        .iter()
        .map(|value| Self::format_fraction(*value))
        .collect::<Vec<String>>()
        .join(", "),
    }
  }

  /// Writes a stored variant name in snake case (`pbr_neutral`), and any other text unchanged.
  pub fn format_choice(value: &str) -> String {
    let is_variant: bool = value.starts_with(|character: char| character.is_ascii_lowercase())
      && value.chars().all(|character| character.is_ascii_alphanumeric());

    if is_variant {
      Self::format_snake_case(value)
    } else {
      value.to_owned()
    }
  }

  /// Parses an LTX flag in any case: `true`, `on`, `yes` or `1`, or `false`, `off`, `no` or `0`.
  fn parse_flag(text: &str) -> Result<bool, String> {
    match text.to_ascii_lowercase().as_str() {
      "true" | "on" | "yes" | "1" => Ok(true),
      "false" | "off" | "no" | "0" => Ok(false),
      _ => Err(format!("'{text}' is no flag: write true or false")),
    }
  }

  /// Parses a finite number.
  fn parse_fraction(text: &str) -> Result<f32, String> {
    text
      .parse::<f32>()
      .ok()
      .filter(|value| value.is_finite())
      .ok_or_else(|| format!("'{text}' is no number"))
  }

  /// Finds the stored value that `text` names, as stored or in snake case; unknown text is returned unchanged and
  /// refused on writing.
  fn parse_choice(values: &[SettingChoice], text: &str) -> String {
    values
      .iter()
      .map(|choice| choice.value.as_str())
      .find(|value| *value == text || Self::format_choice(value) == text)
      .unwrap_or(text)
      .to_owned()
  }

  /// Writes a fraction as the shortest text that reads back equal, such as `1`, `0.7` or `0.00001`.
  pub fn format_fraction(value: f32) -> String {
    value.to_string()
  }

  /// Converts a stored name to snake case, such as `shadowRadius` to `shadow_radius`.
  pub fn format_snake_case(name: &str) -> String {
    let mut formatted: String = String::with_capacity(name.len() + 4);

    for character in name.chars() {
      if character.is_ascii_uppercase() {
        formatted.push('_');
        formatted.push(character.to_ascii_lowercase());
      } else {
        formatted.push(character);
      }
    }

    formatted
  }

  /// Converts a name to camel case, such as `shadow_radius` to `shadowRadius`; an underscore before a digit stays, as
  /// in `wpn_1`.
  pub fn format_camel_case(name: &str) -> String {
    let mut formatted: String = String::with_capacity(name.len());
    let mut is_upper: bool = false;

    for character in name.trim().chars() {
      if character == '_' {
        is_upper = true;
      } else if is_upper && character.is_ascii_digit() {
        formatted.push('_');
        formatted.push(character);
        is_upper = false;
      } else if is_upper {
        formatted.extend(character.to_uppercase());
        is_upper = false;
      } else {
        formatted.push(character);
      }
    }

    formatted
  }

  /// Joins a setting's `keys` in snake case with `separator`.
  pub fn format_path(keys: &[&str], separator: &str) -> String {
    keys
      .iter()
      .map(|key| Self::format_snake_case(key))
      .collect::<Vec<String>>()
      .join(separator)
  }

  /// Lists every setting in declared order as its path ([`Self::format_path`]) and its value as text.
  pub fn list_entries<S: SettingSchema>(settings: &S, separator: &str) -> Vec<(String, String)> {
    let described: SettingNode = S::describe();

    settings
      .list_settings()
      .into_iter()
      .filter_map(|SettingEntry { keys, value }| {
        let field: &SettingField = described.find_field(keys.iter().copied())?;

        Some((
          Self::format_path(&keys, separator),
          Self::format(&field.kind, value.as_ref()),
        ))
      })
      .collect()
  }
}
