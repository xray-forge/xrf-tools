use crate::access::setting_entry::SettingEntry;
use crate::access::setting_value::SettingValue;
use crate::setting_field::SettingField;
use crate::setting_kind::SettingKind;
use crate::setting_node::SettingNode;
use crate::setting_schema::SettingSchema;

/// A setting's value as a config file or a console writes it, read by the kind its schema describes: a flag as
/// LTX writes one (`on`, `yes`, `1` and opposites too), a whole number or a fraction, a choice in snake case
/// (`pbr_neutral`, its stored `pbrNeutral` taken too), a supplied choice as its word, a list comma-separated, and
/// `none` for a setting unset where it may be.
pub struct SettingWords;

impl SettingWords {
  /// What an optional setting is written as while it is unset.
  pub const UNSET: &'static str = "none";

  /// Reads `text` as the value `field` takes, `field` as its schema describes it, a choice's values as stored; none for
  /// `none`, in any case, where the field may be unset. A choice whose own value is `none`, where the field may not be
  /// unset, reads as that value.
  ///
  /// # Errors
  ///
  /// Returns why `text` is no value of the field's kind. A value of its kind it does not take (out of a choice's
  /// values, of a list's length, a whole number's fraction with a part after its point) is the access's to refuse: a
  /// whole number reads from a fraction's text too, as a whole-valued fraction field writes itself (`300.0`).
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

  /// Writes `value`, a value of `kind`, as a file writes it; `none` for none.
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

  /// Writes a choice's stored value as a file does: a variant name in snake case (`pbr_neutral`),
  /// other text as it is.
  pub fn format_choice(value: &str) -> String {
    let is_variant: bool = value.starts_with(|character: char| character.is_ascii_lowercase())
      && value.chars().all(|character| character.is_ascii_alphanumeric());

    if is_variant {
      Self::format_snake_case(value)
    } else {
      value.to_owned()
    }
  }

  /// Parses an LTX flag: `true`, `on`, `yes` or `1` and their opposites, in any case.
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

  /// Takes the stored value `text` names, as stored or as a file writes it (`pbrNeutral` or `pbr_neutral`); one it
  /// does not take stays as written, for the access to refuse.
  fn parse_choice(values: &[String], text: &str) -> String {
    values
      .iter()
      .find(|value| *value == text || Self::format_choice(value) == text)
      .cloned()
      .unwrap_or_else(|| text.to_owned())
  }

  /// Writes a fraction in the shortest text that reads back as it, a whole one with `.0` (`1.0`, `0.7`, `0.00001`).
  pub fn format_fraction(value: f32) -> String {
    let text: String = value.to_string();

    if text.contains(['.', 'e', 'E']) || !value.is_finite() {
      text
    } else {
      format!("{text}.0")
    }
  }

  /// Converts a stored name to the snake case a file writes it in, such as `shadowRadius` to `shadow_radius`.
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

  /// Converts a name to stored camel case, such as `shadow_radius` to `shadowRadius`; an underscore before a digit,
  /// which has no case, stays, so `wpn_1` is stored as written.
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

  /// Writes what names a setting: its `keys`, as typed access lists them, in snake case with `separator` between.
  pub fn format_path(keys: &[&str], separator: &str) -> String {
    keys
      .iter()
      .map(|key| Self::format_snake_case(key))
      .collect::<Vec<String>>()
      .join(separator)
  }

  /// Every setting of `settings` in declared order, by what names it (`format_path`) and with its value written.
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
