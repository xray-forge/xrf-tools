use crate::condlist::Condlist;
use crate::ltx::Ltx;
use crate::scheme::{LtxFieldDataType, TupleSeparator};

/// Scheme of a single field in an LTX section.
#[derive(Clone, Debug)]
pub struct LtxFieldScheme {
  pub data_type: LtxFieldDataType,
  pub is_array: bool,
  pub is_optional: bool,
  pub name: String,
  pub section: String,
  // todo: Add range (min-max) support, add fixed array len support (min-max).
  // todo: Deprecate 'strict'.
}

impl LtxFieldScheme {
  pub fn new_with_optional_type<S, F>(section: S, name: F, data_type: LtxFieldDataType) -> Self
  where
    S: Into<String>,
    F: Into<String>,
  {
    Self {
      data_type,
      is_array: false,
      is_optional: true,
      name: name.into(),
      section: section.into(),
    }
  }

  pub fn new_with_array_optional_type<S, F>(section: S, name: F, data_type: LtxFieldDataType) -> Self
  where
    S: Into<String>,
    F: Into<String>,
  {
    Self {
      data_type,
      is_array: true,
      is_optional: true,
      name: name.into(),
      section: section.into(),
    }
  }

  pub fn new_with_array_type<S, F>(section: S, name: F, data_type: LtxFieldDataType) -> Self
  where
    S: Into<String>,
    F: Into<String>,
  {
    Self {
      data_type,
      is_array: true,
      is_optional: false,
      name: name.into(),
      section: section.into(),
    }
  }

  pub fn new_with_type<S, F>(section: S, name: F, data_type: LtxFieldDataType) -> Self
  where
    S: Into<String>,
    F: Into<String>,
  {
    Self {
      data_type,
      is_array: false,
      is_optional: false,
      name: name.into(),
      section: section.into(),
    }
  }
}

impl LtxFieldScheme {
  /// Checks a field's value against this scheme.
  ///
  /// `Err` carries the reason the value breaks the scheme, which is a finding about the config rather than a failure.
  pub fn validate_value(&self, ltx: &Ltx, field_data: &str) -> Result<(), String> {
    // todo: Do not use ltx as parameter, split section check on higher level or impl 2 separate methods.
    if !self.is_array {
      return self.validate_entry(ltx, field_data);
    }

    let entries: Vec<&str> = field_data
      .split(',')
      .map(str::trim)
      .filter(|entry| !entry.is_empty())
      .collect();

    if entries.is_empty() && !self.is_optional {
      return Err(format!(
        "Invalid value - expected non optional array of {}",
        self.data_type,
      ));
    }

    for entry in entries {
      self.validate_entry(ltx, entry)?;
    }

    Ok(())
  }

  /// Checks one value, or one entry of a list; an optional field that names a section may be empty.
  fn validate_entry(&self, ltx: &Ltx, value: &str) -> Result<(), String> {
    if value.is_empty() && self.is_optional && self.is_section() {
      return Ok(());
    }

    self.validate_value_by_type(ltx, &self.data_type, value)
  }

  /// Checks a value against `data_type`: the field's own, or one of its tuple's.
  fn validate_value_by_type(&self, ltx: &Ltx, data_type: &LtxFieldDataType, value: &str) -> Result<(), String> {
    match data_type {
      LtxFieldDataType::TypeAny => Ok(()),
      LtxFieldDataType::TypeBool => self.validate_bool_type(value),
      LtxFieldDataType::TypeCondlist => self.validate_condlist_type(value),
      LtxFieldDataType::TypeConst(expected) => Self::validate_const(expected, value),
      LtxFieldDataType::TypeEnum(words) => Self::validate_enum_type(words, value),
      LtxFieldDataType::TypeF32 => self.validate_f32_type(value),
      LtxFieldDataType::TypeI16 => self.validate_i16_type(value),
      LtxFieldDataType::TypeI32 => self.validate_i32_type(value),
      LtxFieldDataType::TypeI8 => self.validate_i8_type(value),
      LtxFieldDataType::TypeRgb => self.validate_rgb_type(value),
      LtxFieldDataType::TypeRgba => self.validate_rgba_type(value),
      LtxFieldDataType::TypeSection(words) => self.validate_section_type(ltx, words, value),
      LtxFieldDataType::TypeString => self.validate_string_type(value),
      LtxFieldDataType::TypeTuple(types, types_raw, separator) => {
        self.validate_tuple_type(ltx, types, types_raw, *separator, value)
      }
      LtxFieldDataType::TypeU16 => self.validate_u16_type(value),
      LtxFieldDataType::TypeU32 => self.validate_u32_type(value),
      LtxFieldDataType::TypeU8 => self.validate_u8_type(value),
      LtxFieldDataType::TypeVector => self.validate_vector_type(value),
    }
  }
}

impl LtxFieldScheme {
  /// Returns whether the field names a section.
  pub fn is_section(&self) -> bool {
    matches!(self.data_type, LtxFieldDataType::TypeSection(_))
  }
}

impl LtxFieldScheme {
  fn validate_f32_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<f32>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, floating point number is expected, got '{value}'"
      )),
    }
  }

  fn validate_u32_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<u32>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, unsigned 32 bit number is expected, got '{value}'"
      )),
    }
  }

  fn validate_i32_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<i32>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, signed 32 bit number is expected, got '{value}'"
      )),
    }
  }

  fn validate_u16_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<u16>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, unsigned 16 bit number is expected, got '{value}'"
      )),
    }
  }

  fn validate_i16_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<i16>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, signed 16 bit number is expected, got '{value}'"
      )),
    }
  }

  fn validate_u8_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<u8>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!(
        "Invalid value, unsigned 8 bit number is expected, got '{value}'"
      )),
    }
  }

  fn validate_i8_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<i8>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!("Invalid value, signed 8 bit number is expected, got '{value}'")),
    }
  }

  fn validate_bool_type(&self, value: &str) -> Result<(), String> {
    match value.parse::<bool>() {
      Ok(_) => Ok(()),
      Err(_) => Err(format!("Invalid value, boolean is expected, got '{value}'")),
    }
  }

  /// Checks a vector of three floats, `x,y,z`.
  fn validate_vector_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 3)
  }

  /// Checks a color of three floats, `r,g,b`.
  fn validate_rgb_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 3)
  }

  /// Checks a color of four floats, `r,g,b,a`.
  fn validate_rgba_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 4)
  }

  /// Checks a comma-separated list of exactly `len` floats.
  ///
  /// Space by a comma is allowed, as the engine drops it at load. Space inside a number is not, as the engine joins its
  /// digits.
  fn validate_fixed_float_list_type(&self, value: &str, len: usize) -> Result<(), String> {
    let components: Vec<&str> = value.split(',').map(str::trim).collect();

    if components.len() != len || components.iter().any(|component| component.parse::<f32>().is_err()) {
      Err(format!(
        "Invalid value, comma separated {len} float values expected, got '{value}'"
      ))
    } else {
      Ok(())
    }
  }

  /// Checks a value against the words of an enum.
  fn validate_enum_type(words: &[String], value: &str) -> Result<(), String> {
    if words.iter().any(|word| word == value) {
      Ok(())
    } else {
      Err(format!(
        "Invalid value, one of possible values [{}] expected, got '{value}'",
        words.join(",")
      ))
    }
  }

  /// Checks a value against the types of a tuple, as declared in `types_raw`.
  fn validate_tuple_type(
    &self,
    ltx: &Ltx,
    types: &[LtxFieldDataType],
    types_raw: &[String],
    separator: TupleSeparator,
    value: &str,
  ) -> Result<(), String> {
    let values: Vec<&str> = value.split(separator.as_char()).map(str::trim).collect();
    let required_count: usize = types_raw
      .iter()
      .filter(|it| !LtxFieldDataType::is_field_data_optional(it))
      .count();

    if values.len() < required_count || values.len() > types.len() {
      return Err(format!(
        "Invalid value, {required_count} {} separated values required, provided {} ('{value}' in '{}' field)",
        separator.as_name(),
        values.len(),
        types_raw.join(", ")
      ));
    }

    // Every type is checked, and a value missing from the end counts as empty.
    for (index, (data_type, declared)) in types.iter().zip(types_raw).enumerate() {
      let current: &str = values.get(index).copied().unwrap_or("");

      if current.is_empty() && LtxFieldDataType::is_field_data_optional(declared) {
        continue;
      }

      self
        .validate_value_by_type(ltx, data_type, current)
        .map_err(|error| format!("Tuple error [{}] at [{index}] - {error}", types_raw.join(",")))?;
    }

    Ok(())
  }

  /// Checks a value against a constant.
  fn validate_const(expected: &str, value: &str) -> Result<(), String> {
    if expected == value {
      Ok(())
    } else {
      Err(format!(
        "Invalid value, constant '{expected}' is expected, got '{value}'"
      ))
    }
  }

  /// Checks that a value names a section `ltx` defines, or is one of `words`.
  ///
  /// The empty name is refused, though `ltx` holds a section of that name for the keys above its first header.
  fn validate_section_type(&self, ltx: &Ltx, words: &[String], value: &str) -> Result<(), String> {
    if words.iter().any(|word| word == value) || (!value.is_empty() && ltx.has_section(value)) {
      Ok(())
    } else {
      Err(format!(
        "Unexpected value - section [{value}] is not defined in file scope"
      ))
    }
  }

  fn validate_condlist_type(&self, value: &str) -> Result<(), String> {
    if value.is_empty() && !self.is_optional {
      return Err(String::from("Invalid value - condlist is expected, got empty field"));
    }

    if value.is_empty() {
      return Ok(());
    }

    Condlist::parse(value).map(|_| ()).map_err(|error| error.to_string())
  }

  fn validate_string_type(&self, value: &str) -> Result<(), String> {
    if value.is_empty() && !self.is_optional {
      Err(String::from("Invalid value - string is expected, got empty field"))
    } else {
      Ok(())
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::LtxFieldScheme;
  use crate::ltx::Ltx;
  use crate::scheme::LtxFieldDataType;

  #[test]
  fn test_u32_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeI32);

    assert!(scheme.validate_u32_type(&u32::MIN.to_string()).is_ok());
    assert!(scheme.validate_u32_type(&i32::MAX.to_string()).is_ok());

    assert!(
      scheme
        .validate_u32_type(&(i64::from(u32::MIN) - 1).to_string())
        .is_err()
    );
    assert!(
      scheme
        .validate_u32_type(&(i64::from(u32::MAX) + 1).to_string())
        .is_err()
    );

    assert!(scheme.validate_u32_type("a").is_err());
    assert!(scheme.validate_u32_type("true").is_err());
    assert!(scheme.validate_u32_type(",").is_err());
    assert!(scheme.validate_u32_type("").is_err());
  }

  #[test]
  fn test_i32_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeI32);

    assert!(scheme.validate_i32_type(&i32::MIN.to_string()).is_ok());
    assert!(scheme.validate_i32_type(&i32::MAX.to_string()).is_ok());

    assert!(
      scheme
        .validate_i32_type(&(i64::from(i32::MIN) - 1).to_string())
        .is_err()
    );
    assert!(
      scheme
        .validate_i32_type(&(i64::from(i32::MAX) + 1).to_string())
        .is_err()
    );

    assert!(scheme.validate_i32_type("a").is_err());
    assert!(scheme.validate_i32_type("true").is_err());
    assert!(scheme.validate_i32_type(",").is_err());
    assert!(scheme.validate_i32_type("").is_err());
  }

  #[test]
  fn test_u16_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeU16);

    assert!(scheme.validate_u16_type(&u16::MIN.to_string()).is_ok());
    assert!(scheme.validate_u16_type(&u16::MAX.to_string()).is_ok());

    assert!(
      scheme
        .validate_u16_type(&(i32::from(u16::MIN) - 1).to_string())
        .is_err()
    );
    assert!(
      scheme
        .validate_u16_type(&(i32::from(u16::MAX) + 1).to_string())
        .is_err()
    );

    assert!(scheme.validate_u16_type("a").is_err());
    assert!(scheme.validate_u16_type("true").is_err());
    assert!(scheme.validate_u16_type(",").is_err());
    assert!(scheme.validate_u16_type("").is_err());
  }

  #[test]
  fn test_i16_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeI16);

    assert!(scheme.validate_i16_type(&i16::MIN.to_string()).is_ok());
    assert!(scheme.validate_i16_type(&i16::MAX.to_string()).is_ok());

    assert!(
      scheme
        .validate_i16_type(&(i32::from(i16::MIN) - 1).to_string())
        .is_err()
    );
    assert!(
      scheme
        .validate_i16_type(&(i32::from(i16::MAX) + 1).to_string())
        .is_err()
    );

    assert!(scheme.validate_i16_type("a").is_err());
    assert!(scheme.validate_i16_type("true").is_err());
    assert!(scheme.validate_i16_type(",").is_err());
    assert!(scheme.validate_i16_type("").is_err());
  }

  #[test]
  fn test_u8_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeU8);

    assert!(scheme.validate_u8_type(&u8::MIN.to_string()).is_ok());
    assert!(scheme.validate_u8_type(&u8::MAX.to_string()).is_ok());

    assert!(scheme.validate_u8_type(&(i32::from(u8::MIN) - 1).to_string()).is_err());
    assert!(scheme.validate_u8_type(&(i32::from(u8::MAX) + 1).to_string()).is_err());

    assert!(scheme.validate_u8_type("a").is_err());
    assert!(scheme.validate_u8_type("true").is_err());
    assert!(scheme.validate_u8_type(",").is_err());
    assert!(scheme.validate_u8_type("").is_err());
  }

  #[test]
  fn test_i8_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeI8);

    assert!(scheme.validate_i8_type(&i8::MIN.to_string()).is_ok());
    assert!(scheme.validate_i8_type(&i8::MAX.to_string()).is_ok());

    assert!(scheme.validate_i8_type(&(i32::from(i8::MIN) - 1).to_string()).is_err());
    assert!(scheme.validate_i8_type(&(i32::from(i8::MAX) + 1).to_string()).is_err());

    assert!(scheme.validate_i8_type("a").is_err());
    assert!(scheme.validate_i8_type("true").is_err());
    assert!(scheme.validate_i8_type(",").is_err());
    assert!(scheme.validate_i8_type("").is_err());
  }

  #[test]
  fn test_bool_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeBool);

    assert!(scheme.validate_bool_type("true").is_ok());
    assert!(scheme.validate_bool_type("false").is_ok());

    assert!(scheme.validate_bool_type("1,2,3,4").is_err());
    assert!(scheme.validate_bool_type("1").is_err());
    assert!(scheme.validate_bool_type("0").is_err());
    assert!(scheme.validate_bool_type("").is_err());
  }

  #[test]
  fn test_condlist_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_type("test_section", "test_field", LtxFieldDataType::TypeCondlist);

    assert!(
      scheme
        .validate_condlist_type("{+info -other} enabled, fallback %=set_active_task(test)%")
        .is_ok()
    );
    assert!(scheme.validate_condlist_type("{+info} %=mech_discount(0.95)%").is_ok());

    assert!(scheme.validate_condlist_type("").is_err());
    assert!(scheme.validate_condlist_type("{+} enabled").is_err());
    assert!(scheme.validate_condlist_type("enabled %effect").is_err());
  }
  #[test]
  fn test_string_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_type("test_section", "test_field", LtxFieldDataType::TypeString);

    assert!(scheme.validate_string_type("true").is_ok());
    assert!(scheme.validate_string_type("false").is_ok());
    assert!(scheme.validate_string_type("0").is_ok());
    assert!(scheme.validate_string_type("1").is_ok());
    assert!(scheme.validate_string_type("-1").is_ok());
    assert!(scheme.validate_string_type(",").is_ok());
    assert!(scheme.validate_string_type(",,,,,,").is_ok());

    assert!(scheme.validate_string_type("").is_err());
  }

  #[test]
  fn test_string_array_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_array_type("test_section", "test_field", LtxFieldDataType::TypeString);

    let ltx: Ltx = Ltx::new();

    assert!(scheme.validate_value(&ltx, "true").is_ok());
    assert!(scheme.validate_value(&ltx, "false").is_ok());
    assert!(scheme.validate_value(&ltx, "0").is_ok());
    assert!(scheme.validate_value(&ltx, "1").is_ok());
    assert!(scheme.validate_value(&ltx, "-1").is_ok());

    assert!(scheme.validate_value(&ltx, ",").is_err());
    assert!(scheme.validate_value(&ltx, ",,,,,,,,,").is_err());
    assert!(scheme.validate_value(&ltx, ",,,   , ,     ,").is_err());
    assert!(scheme.validate_value(&ltx, "").is_err());
  }

  // A required list of sections must name at least one, each defined.
  #[test]
  fn judges_a_section_list_as_any_list() -> XrfResult {
    let ltx: Ltx = Ltx::read_from_str("[ammo_a]\n[ammo_b]\n")?;
    let required: LtxFieldScheme =
      LtxFieldScheme::new_with_array_type("test_section", "test_field", LtxFieldDataType::TypeSection(Vec::new()));
    let optional: LtxFieldScheme = LtxFieldScheme::new_with_array_optional_type(
      "test_section",
      "test_field",
      LtxFieldDataType::TypeSection(Vec::new()),
    );

    assert!(required.validate_value(&ltx, "ammo_a, ammo_b").is_ok());
    assert!(required.validate_value(&ltx, "ammo_a, ammo_c").is_err());
    assert!(required.validate_value(&ltx, "").is_err());
    assert!(required.validate_value(&ltx, " , ").is_err());
    assert!(optional.validate_value(&ltx, "").is_ok());

    Ok(())
  }

  #[test]
  fn takes_a_listed_word_in_a_sections_place_and_an_empty_optional_one() -> XrfResult {
    let ltx: Ltx = Ltx::read_from_str("[icon_rifle]\n")?;
    let plain: LtxFieldScheme =
      LtxFieldScheme::new_with_type("test_section", "test_field", LtxFieldDataType::TypeSection(Vec::new()));
    let worded: LtxFieldScheme = LtxFieldScheme::new_with_optional_type(
      "test_section",
      "test_field",
      LtxFieldDataType::from_field_data("?section:none").expect("a section type"),
    );

    for value in ["icon_rifle", "none", ""] {
      assert!(worded.validate_value(&ltx, value).is_ok(), "{value}");
    }

    assert!(worded.validate_value(&ltx, "icon_rifel").is_err());
    assert!(plain.validate_value(&ltx, "none").is_err());
    assert!(plain.validate_value(&ltx, "").is_err());

    Ok(())
  }

  #[test]
  fn test_string_optional_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeString);

    assert!(scheme.validate_string_type("true").is_ok());
    assert!(scheme.validate_string_type("false").is_ok());
    assert!(scheme.validate_string_type("0").is_ok());
    assert!(scheme.validate_string_type("1").is_ok());
    assert!(scheme.validate_string_type("-1").is_ok());
    assert!(scheme.validate_string_type(",").is_ok());
    assert!(scheme.validate_string_type(",,,,,,").is_ok());

    assert!(scheme.validate_string_type("").is_ok());
  }

  #[test]
  fn test_vector_validation() {
    let scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeVector);

    assert!(scheme.validate_vector_type("1,2,3").is_ok());
    assert!(scheme.validate_vector_type("-2,2.5,-0.0025").is_ok());
    assert!(scheme.validate_vector_type("-1.5,-2.5,-3.1").is_ok());

    assert!(scheme.validate_vector_type("").is_err());
    assert!(scheme.validate_vector_type("1,2,3,4").is_err());
    assert!(scheme.validate_vector_type("1,2").is_err());
    assert!(scheme.validate_vector_type("-1,2.0").is_err());
    assert!(scheme.validate_vector_type("a,b,c").is_err());
    // A component that is not a number breaks the value rather than going uncounted.
    assert!(scheme.validate_vector_type("1,2,x,3").is_err());
    assert!(scheme.validate_vector_type("1,,2,3").is_err());
    // The engine drops space by a comma at load, but space inside a number joins its digits.
    assert!(scheme.validate_vector_type("1, 2, 3").is_ok());
    assert!(scheme.validate_vector_type("1 , 2 ,3").is_ok());
    assert!(scheme.validate_vector_type("1,2 2,3").is_err());
    assert!(scheme.validate_rgba_type("0.1,0.2,0.3,0.4").is_ok());
    assert!(scheme.validate_rgba_type("0.1,0.2,0.3,0.4,oops").is_err());
  }

  fn parse_scheme(declared: &str) -> LtxFieldScheme {
    LtxFieldScheme {
      data_type: LtxFieldDataType::from_field_data(declared).expect(declared),
      is_array: LtxFieldDataType::is_field_data_array(declared),
      is_optional: LtxFieldDataType::is_field_data_optional(declared),
      name: String::from("test_field"),
      section: String::from("test_section"),
    }
  }

  fn assert_judged(declared: &str, accepted: &[&str], refused: &[&str]) {
    let ltx: Ltx = Ltx::read_from_str("above = 1\n[ammo_a]\n").expect("a config");
    let scheme: LtxFieldScheme = parse_scheme(declared);

    for value in accepted {
      assert_eq!(scheme.validate_value(&ltx, value), Ok(()), "{declared}: '{value}'");
    }

    for value in refused {
      assert!(scheme.validate_value(&ltx, value).is_err(), "{declared}: '{value}'");
    }
  }

  #[test]
  fn test_enum_validation() {
    assert_judged("?enum:a,b_c,d", &["a", "b_c", "d"], &["", "e", "f", "1"]);
  }

  #[test]
  fn test_const_validation() {
    assert_judged("?const:fixed value", &["fixed value"], &["", "fixed"]);

    // Both stay quoted, so a constant containing spaces has clear bounds.
    assert_eq!(
      parse_scheme("const:fixed value").validate_value(&Ltx::new(), "other"),
      Err(String::from(
        "Invalid value, constant 'fixed value' is expected, got 'other'"
      ))
    );
  }

  #[test]
  fn test_tuple_validation() {
    assert_judged(
      "?tuple:f32,string,bool",
      &["15.25, abc, true", "-12.50, def, false", "0, a, true"],
      &["", "e", "f", "1", "10,,true_true", "10,,1", "a,b,c", "a,b,c,d"],
    );
  }

  #[test]
  fn test_tuple_validation_optionals() {
    assert_judged(
      "?tuple:f32,string,?string,?bool",
      &[
        "15.25, xxx, abc, true",
        "-12.50, xxx, def, false",
        "0, xxx, a, true",
        "0, xxx, a",
        "0, xxx",
        "0, true,,",
        "0, 1,,",
      ],
      &[
        ", xxx, a, true",
        ", a, true",
        ", , , true",
        ", , ,",
        "",
        "e",
        "f",
        "10,xxx,,,,,,,,,,",
        "10,xxx,test,true,true",
        "10,xxx,test,true_true",
        "10xxx,,,true_true",
        "10,,,1",
        "a,b",
        "a,b,c",
        "a,b,c,d",
      ],
    );
  }

  #[test]
  fn a_tuple_checks_words_constants_and_sections_as_a_field_does() {
    assert_judged("tuple:f32,(enum:a,b)", &["1, a", "1, b"], &["1, c", "1", "x, a"]);
    assert_judged("tuple:f32,(?enum:a,b)", &["1, a", "1", "1,"], &["1, c"]);
    assert_judged("tuple:f32,const:x", &["1, x"], &["1, y", "1,"]);
    assert_judged("section", &["ammo_a"], &["ammo_b", ""]);
    assert_judged("?tuple:section,f32", &["ammo_a, 1"], &["ammo_b, 1", ", 1"]);
    assert_judged(
      "tuple:(section:none,off),f32",
      &["ammo_a, 1", "none, 1", "off, 1"],
      &["ammo_b, 1"],
    );

    assert_eq!(
      parse_scheme("tuple:f32,(enum:a,b)").validate_value(&Ltx::new(), "1, c"),
      Err(String::from(
        "Tuple error [f32,(enum:a,b)] at [1] - Invalid value, one of possible values [a,b] expected, got 'c'"
      ))
    );
  }

  #[test]
  fn test_pipe_tuple_condlist_validation() {
    assert_judged(
      "?tuple@pipe:string,condlist",
      &["signal | {+info} next_state", " | {+info} next_state", "signal |"],
      &["signal | {+}"],
    );
  }
}
