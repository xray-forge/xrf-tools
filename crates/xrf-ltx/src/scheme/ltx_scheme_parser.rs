use xrf_collections::indexmap::map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path_or;

use crate::dialect::{LtxDialect, LtxResolution, LtxResolveRequest, LtxStandardDialect};
use crate::ltx::{Ltx, Section};
use crate::scheme::{LtxFieldDataType, LtxFieldScheme, LtxSectionScheme, LtxSectionSchemes};
use crate::source::LtxDocumentSource;
use crate::syntax::{LTX_SCHEME_FIELD, LTX_SCHEME_STRICT_FIELD, LTX_SYMBOL_SCHEME, VIRTUAL_LTX_PATH};

/// Parser of LTX scheme files.
#[derive(Clone, Debug)]
pub struct LtxSchemeParser {}

impl LtxSchemeParser {
  /// Returns the error for an invalid scheme declaration, a defect of the scheme files rather than of the checked
  /// configs.
  pub(crate) fn new_declaration_error(section: &str, field: &str, message: &str) -> XrfError {
    XrfError::invalid(format!("Ltx scheme [{section}] {field} : {message}"))
  }

  /// Parses the section schemes `files` declare, each resolved under standard rules through `source`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read, a declaration is invalid, or two declarations share a name, in one
  /// file or across files.
  pub fn parse_from_source<P: AsRef<str>>(
    source: &dyn LtxDocumentSource,
    files: impl IntoIterator<Item = P>,
  ) -> XrfResult<LtxSectionSchemes> {
    let mut schemes: LtxSectionSchemes = Default::default();

    for file in files {
      let resolved: LtxResolution = LtxStandardDialect.resolve(file.as_ref(), source, LtxResolveRequest::plain())?;

      Self::absorb(&mut schemes, &resolved.ltx)?;
    }

    Ok(schemes)
  }

  /// Parses the section schemes of one resolved scheme file.
  ///
  /// # Errors
  ///
  /// Returns an error for a section that is not a scheme declaration, or a declaration that is invalid.
  pub fn parse_from_ltx(ltx: &Ltx) -> XrfResult<LtxSectionSchemes> {
    let mut schemes: LtxSectionSchemes = Default::default();

    Self::absorb(&mut schemes, ltx)?;

    Ok(schemes)
  }

  /// Adds the declarations of one scheme document to `schemes`.
  fn absorb(schemes: &mut LtxSectionSchemes, ltx: &Ltx) -> XrfResult {
    for (name, section) in ltx {
      if !name.starts_with(LTX_SYMBOL_SCHEME) {
        return Err(XrfError::invalid(format!(
          "Failed to parse ltx schemes - scheme section declaration should be prefixed with $, \
           got [{name}]"
        )));
      }

      match schemes.entry(name.into()) {
        Entry::Occupied(_) => {
          return Err(XrfError::invalid(format!(
            "Failed to parse ltx schemes - duplicate declaration of [{name}] section when reading '{}'",
            format_path_or(ltx.path.as_deref(), VIRTUAL_LTX_PATH)
          )));
        }
        Entry::Vacant(entry) => {
          entry.insert(Self::parse_section_scheme(name, section)?);
        }
      }
    }

    Ok(())
  }

  /// Parses the scheme a section declares.
  fn parse_section_scheme(section_name: &str, section: &Section) -> XrfResult<LtxSectionScheme> {
    let mut scheme: LtxSectionScheme = LtxSectionScheme::new(section_name);

    // Every scheme accepts the `$scheme` field.
    scheme.fields.insert(
      LTX_SCHEME_FIELD.into(),
      LtxFieldScheme {
        data_type: LtxFieldDataType::TypeString,
        is_array: false,
        is_optional: false,
        name: LTX_SCHEME_FIELD.into(),
        section: section_name.into(),
      },
    );

    for (field_name, value) in section {
      match field_name {
        LTX_SCHEME_STRICT_FIELD => {
          scheme.is_strict = Self::parse_strict_mode(field_name, section_name, value)?;
        }
        _ => {
          scheme.fields.insert(
            field_name.into(),
            Self::parse_field_scheme(field_name, section_name, value)?,
          );
        }
      }
    }

    Ok(scheme)
  }

  /// Parses the scheme of one field.
  fn parse_field_scheme(field_name: &str, section_name: &str, field_data: &str) -> XrfResult<LtxFieldScheme> {
    let data_type: LtxFieldDataType = LtxFieldDataType::from_field_data(field_name, section_name, field_data)?;

    if data_type == LtxFieldDataType::TypeUnknown {
      return Err(XrfError::invalid(format!(
        "Invalid ltx [{section_name}] {field_name} configuration, unknown type '{field_data}' supplied",
      )));
    }

    Ok(LtxFieldScheme {
      data_type,
      is_array: LtxFieldDataType::is_field_data_array(field_data),
      is_optional: LtxFieldDataType::is_field_data_optional(field_data),
      name: field_name.into(),
      section: section_name.into(),
    })
  }

  /// Parses the strict mode flag of a scheme.
  fn parse_strict_mode(field_name: &str, section_name: &str, field_data: &str) -> XrfResult<bool> {
    field_data.parse::<bool>().map_err(|error| {
      XrfError::invalid(format!(
        "Invalid scheme declaration, unexpected value for [{section_name}] {field_name} - '{field_data}', boolean expected ({error})"
      ))
    })
  }
}

#[cfg(test)]
mod tests {
  use super::LtxSchemeParser;
  use crate::ltx::Section;

  #[test]
  fn parses_dollar_strict_scheme_metadata() {
    let mut section: Section = Section::new();

    section.insert("$strict", "true");

    let scheme = LtxSchemeParser::parse_section_scheme("$test", &section).unwrap();

    assert!(scheme.is_strict);
    assert!(!scheme.fields.contains_key("$strict"));
  }
}
