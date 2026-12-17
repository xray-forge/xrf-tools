use crate::condlist::Condlist;
use crate::ltx::Ltx;
use crate::scheme::LtxFieldDataType;

/// Scheme definition for single field in LTX file section.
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
  // todo: Do not use ltx as parameter, split section check on higher level or impl 2 separate methods.
  /// Validate provided value based on current field schema definition.
  ///
  /// `Err` carries why the value breaks the scheme. A violation is a finding about the config being judged rather than
  /// a failure of the check, so the caller decides where it belongs and what to name it by.
  pub fn validate_value(&self, ltx: &Ltx, field_data: &str) -> Result<(), String> {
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

  /// Validate one value, or one entry of a list: a section has to be defined in the config judged, unless the field
  /// takes that word in its place, or may be left out and is left empty.
  fn validate_entry(&self, ltx: &Ltx, value: &str) -> Result<(), String> {
    match &self.data_type {
      LtxFieldDataType::TypeSection(words) if words.iter().any(|word| word == value) => Ok(()),
      LtxFieldDataType::TypeSection(_) if value.is_empty() && self.is_optional => Ok(()),
      LtxFieldDataType::TypeSection(_) => self.validate_section_type_defined(ltx, value),
      data_type => self.validate_data_entry_by_type(data_type, value),
    }
  }

  fn validate_data_entry_by_type(&self, field_type: &LtxFieldDataType, field_data: &str) -> Result<(), String> {
    match field_type {
      LtxFieldDataType::TypeAny => Ok(()),
      LtxFieldDataType::TypeBool => self.validate_bool_type(field_data),
      LtxFieldDataType::TypeCondlist => self.validate_condlist_type(field_data),
      LtxFieldDataType::TypeConst(_) => self.validate_const(field_data),
      LtxFieldDataType::TypeEnum(_) => self.validate_enum_type(field_data),
      LtxFieldDataType::TypeF32 => self.validate_f32_type(field_data),
      LtxFieldDataType::TypeI16 => self.validate_i16_type(field_data),
      LtxFieldDataType::TypeI32 => self.validate_i32_type(field_data),
      LtxFieldDataType::TypeI8 => self.validate_i8_type(field_data),
      LtxFieldDataType::TypeRgb => self.validate_rgb_type(field_data),
      LtxFieldDataType::TypeRgba => self.validate_rgba_type(field_data),
      LtxFieldDataType::TypeSection(_) => self.validate_section_type(field_data),
      LtxFieldDataType::TypeString => self.validate_string_type(field_data),
      LtxFieldDataType::TypeTuple(_, _, _) => self.validate_tuple_type(field_data),
      LtxFieldDataType::TypeU16 => self.validate_u16_type(field_data),
      LtxFieldDataType::TypeU32 => self.validate_u32_type(field_data),
      LtxFieldDataType::TypeU8 => self.validate_u8_type(field_data),
      LtxFieldDataType::TypeUnknown => Ok(()),
      LtxFieldDataType::TypeVector => self.validate_vector_type(field_data),
    }
  }
}

impl LtxFieldScheme {
  // Whether field is defined as section.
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

  /// Validate if provided value is correct comma separated vector.
  /// Expected value like `x,y,z` in f32 format.
  fn validate_vector_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 3)
  }

  /// Validate if provided value is correct comma separated rgb.
  /// Expected value like `r,g,b` in f32 format.
  fn validate_rgb_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 3)
  }

  /// Validate if provided value is correct comma separated rgba.
  /// Expected value like `r,g,b,a` in f32 format.
  fn validate_rgba_type(&self, value: &str) -> Result<(), String> {
    self.validate_fixed_float_list_type(value, 4)
  }

  /// Validate if provided value is correct list of floats with defined len.
  ///
  /// Every component has to be a number: one that is not is a broken value, not one fewer component to count. Space
  /// by a comma is fine, as the engine drops it at load; space inside a number is not, as the engine joins its digits.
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

  /// Validate if provided value is correct enumeration defined field.
  fn validate_enum_type(&self, value: &str) -> Result<(), String> {
    match &self.data_type {
      LtxFieldDataType::TypeEnum(allowed_values) => {
        if allowed_values.is_empty() {
          Err(String::from("Unexpected enum check - list of possible values is empty"))
        } else if allowed_values.contains(&value.into()) {
          Ok(())
        } else {
          Err(format!(
            "Invalid value, one of possible values [{}] expected, got '{value}'",
            allowed_values.join(",")
          ))
        }
      }
      _ => Err(String::from(
        "Unexpected enum type check, trying to validate enum with non-enum field",
      )),
    }
  }

  /// Validate if provided value matches tuple description.
  fn validate_tuple_type(&self, value: &str) -> Result<(), String> {
    match &self.data_type {
      LtxFieldDataType::TypeTuple(types, types_raw, separator) => {
        if types.is_empty() {
          Err(String::from(
            "Unexpected tuple check - list of possible values is empty",
          ))
        } else {
          let values: Vec<&str> = value.split(separator.as_char()).map(|it| it.trim()).collect();
          let values_count: usize = values.len();
          let required_values_count: usize = types_raw
            .iter()
            .filter(|it| !LtxFieldDataType::is_field_data_optional(it))
            .count();

          if values_count < required_values_count || values_count > types.len() {
            Err(format!(
              "Invalid value, {} {} separated values required, provided {} ('{}' in '{}' field)",
              required_values_count,
              separator.as_name(),
              values_count,
              value,
              types_raw.join(", ")
            ))
          } else {
            // Every type is checked, a value missing from the end standing as empty; there are never more values
            // than types, as checked above.
            for (it, (current_type, current_raw)) in types.iter().zip(types_raw).enumerate() {
              let current_value: &str = values.get(it).copied().unwrap_or("");

              // Skip optional values with empty data, do not validate.
              if current_value.is_empty() && LtxFieldDataType::is_field_data_optional(current_raw) {
                continue;
              }

              if let Err(error) = self.validate_data_entry_by_type(current_type, current_value) {
                return Err(format!("Tuple error [{}] at [{}] - {}", types_raw.join(","), it, error));
              }
            }

            Ok(())
          }
        }
      }
      _ => Err(String::from(
        "Unexpected tuple type check, trying to validate tuple with non-tuple field",
      )),
    }
  }

  /// Validate if provided value matches const description.
  fn validate_const(&self, value: &str) -> Result<(), String> {
    match &self.data_type {
      LtxFieldDataType::TypeConst(const_value) => {
        if const_value.is_empty() {
          Err(String::from("Unexpected const check - value is empty"))
        } else if const_value != value {
          Err(format!(
            "Invalid value, constant '{const_value}' is expected, got '{value}'"
          ))
        } else {
          Ok(())
        }
      }
      _ => Err(String::from(
        "Unexpected const type check, trying to validate const with non-const field",
      )),
    }
  }

  fn validate_section_type(&self, _: &str) -> Result<(), String> {
    Ok(())
  }

  fn validate_section_type_defined(&self, ltx: &Ltx, value: &str) -> Result<(), String> {
    if ltx.has_section(value) {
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
  use crate::scheme::{LtxFieldDataType, TupleSeparator};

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

  // A list of sections is a list as any other: a required one has to name at least one, each defined.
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
      LtxFieldDataType::from_field_data("test_field", "test_section", "?section:none")?,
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
    // The engine drops space by a comma at load; space inside a number joins its digits, which no one means.
    assert!(scheme.validate_vector_type("1, 2, 3").is_ok());
    assert!(scheme.validate_vector_type("1 , 2 ,3").is_ok());
    assert!(scheme.validate_vector_type("1,2 2,3").is_err());
    assert!(scheme.validate_rgba_type("0.1,0.2,0.3,0.4").is_ok());
    assert!(scheme.validate_rgba_type("0.1,0.2,0.3,0.4,oops").is_err());
  }

  #[test]
  fn test_enum_validation() {
    let mut scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeVector);

    assert!(scheme.validate_enum_type("a").is_err());

    scheme.data_type = LtxFieldDataType::TypeEnum(vec![String::from("a"), String::from("b_c"), String::from("d")]);

    assert!(scheme.validate_enum_type("a").is_ok());
    assert!(scheme.validate_enum_type("b_c").is_ok());
    assert!(scheme.validate_enum_type("d").is_ok());

    assert!(scheme.validate_enum_type("").is_err());
    assert!(scheme.validate_enum_type("e").is_err());
    assert!(scheme.validate_enum_type("f").is_err());
    assert!(scheme.validate_enum_type("1").is_err());
  }

  #[test]
  fn test_const_validation() {
    let mut scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeVector);

    assert!(scheme.validate_const("a").is_err());

    scheme.data_type = LtxFieldDataType::TypeConst(String::from("fixed value"));

    assert!(scheme.validate_const("fixed value").is_ok());

    assert!(scheme.validate_const("").is_err());
    assert!(scheme.validate_const("fixed").is_err());

    // Both operands stay quoted so a constant containing spaces keeps a recoverable boundary.
    assert_eq!(
      scheme
        .validate_const("other")
        .expect_err("Expected mismatching constant to be rejected"),
      "Invalid value, constant 'fixed value' is expected, got 'other'"
    );
  }

  #[test]
  fn test_tuple_validation() {
    let mut scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeVector);

    assert!(scheme.validate_enum_type("a").is_err());

    scheme.data_type = LtxFieldDataType::TypeTuple(
      vec![
        LtxFieldDataType::TypeF32,
        LtxFieldDataType::TypeString,
        LtxFieldDataType::TypeBool,
      ],
      vec![String::from("f32"), String::from("string"), String::from("bool")],
      TupleSeparator::Comma,
    );

    assert!(scheme.validate_tuple_type("15.25, abc, true").is_ok());
    assert!(scheme.validate_tuple_type("-12.50, def, false").is_ok());
    assert!(scheme.validate_tuple_type("0, a, true").is_ok());

    assert!(scheme.validate_tuple_type("").is_err());
    assert!(scheme.validate_tuple_type("e").is_err());
    assert!(scheme.validate_tuple_type("f").is_err());
    assert!(scheme.validate_tuple_type("1").is_err());
    assert!(scheme.validate_tuple_type("10,,true_true").is_err());
    assert!(scheme.validate_tuple_type("10,,1").is_err());
    assert!(scheme.validate_tuple_type("a,b,c").is_err());
    assert!(scheme.validate_tuple_type("a,b,c,d").is_err());
  }

  #[test]
  fn test_tuple_validation_optionals() {
    let mut scheme: LtxFieldScheme =
      LtxFieldScheme::new_with_optional_type("test_section", "test_field", LtxFieldDataType::TypeVector);

    assert!(scheme.validate_enum_type("a").is_err());

    scheme.data_type = LtxFieldDataType::TypeTuple(
      vec![
        LtxFieldDataType::TypeF32,
        LtxFieldDataType::TypeString,
        LtxFieldDataType::TypeString,
        LtxFieldDataType::TypeBool,
      ],
      vec![
        String::from("f32"),
        String::from("string"),
        String::from("?string"),
        String::from("?bool"),
      ],
      TupleSeparator::Comma,
    );

    assert!(scheme.validate_tuple_type("15.25, xxx, abc, true").is_ok());
    assert!(scheme.validate_tuple_type("-12.50, xxx, def, false").is_ok());
    assert!(scheme.validate_tuple_type("0, xxx, a, true").is_ok());
    assert!(scheme.validate_tuple_type("0, xxx, a").is_ok());
    assert!(scheme.validate_tuple_type("0, xxx").is_ok());
    assert!(scheme.validate_tuple_type("0, true,,").is_ok());
    assert!(scheme.validate_tuple_type("0, 1,,").is_ok());

    assert!(scheme.validate_tuple_type(", xxx, a, true").is_err());
    assert!(scheme.validate_tuple_type(", a, true").is_err());
    assert!(scheme.validate_tuple_type(", , , true").is_err());
    assert!(scheme.validate_tuple_type(", , ,").is_err());
    assert!(scheme.validate_tuple_type("").is_err());
    assert!(scheme.validate_tuple_type("e").is_err());
    assert!(scheme.validate_tuple_type("f").is_err());
    assert!(scheme.validate_tuple_type("10,xxx,,,,,,,,,,").is_err());
    assert!(scheme.validate_tuple_type("10,xxx,test,true,true").is_err());
    assert!(scheme.validate_tuple_type("10,xxx,test,true_true").is_err());
    assert!(scheme.validate_tuple_type("10xxx,,,true_true").is_err());
    assert!(scheme.validate_tuple_type("10,,,1").is_err());
    assert!(scheme.validate_tuple_type("a,b").is_err());
    assert!(scheme.validate_tuple_type("a,b,c").is_err());
    assert!(scheme.validate_tuple_type("a,b,c,d").is_err());
  }

  #[test]
  fn test_pipe_tuple_condlist_validation() {
    let data_type: LtxFieldDataType =
      LtxFieldDataType::from_field_data("on_signal", "test_section", "tuple@pipe:string,condlist")
        .expect("Expected pipe tuple type to parse");
    let scheme: LtxFieldScheme = LtxFieldScheme::new_with_optional_type("test_section", "on_signal", data_type);

    assert!(
      scheme
        .validate_data_entry_by_type(&scheme.data_type, "signal | {+info} next_state")
        .is_ok()
    );
    assert!(
      scheme
        .validate_data_entry_by_type(&scheme.data_type, " | {+info} next_state")
        .is_ok()
    );
    assert!(
      scheme
        .validate_data_entry_by_type(&scheme.data_type, "signal | {+}")
        .is_err()
    );
    assert!(
      scheme
        .validate_data_entry_by_type(&scheme.data_type, "signal |")
        .is_ok()
    );
  }
}
