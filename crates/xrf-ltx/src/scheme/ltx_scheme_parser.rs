use xrf_collections::{HashMap, OrderedSet};
use xrf_fs::format_path_or;

use crate::dialect::{LtxDialect, LtxFieldOrigin, LtxProvenance, LtxResolution, LtxResolveRequest, LtxStandardDialect};
use crate::document::{LtxDocument, LtxItemKind};
use crate::ltx::{Ltx, Section};
use crate::scheme::{LtxFieldDataType, LtxFieldScheme, LtxSchemeDeclarations, LtxSchemeError, LtxSectionScheme};
use crate::source::LtxDocumentSource;
use crate::syntax::{LTX_SCHEME_FIELD, LTX_SCHEME_STRICT_FIELD, LTX_SYMBOL_SCHEME, ROOT_SECTION, VIRTUAL_LTX_PATH};

/// Parser of LTX scheme files.
#[derive(Clone, Debug)]
pub struct LtxSchemeParser {}

impl LtxSchemeParser {
  /// Parses the section schemes `files` declare, each resolved under standard rules through `source`.
  ///
  /// A defect costs only the declaration it is in: a file that cannot be read declares nothing, a field of an invalid
  /// type accepts any value, and of two schemes with one name the first stays.
  pub fn parse_from_source<P: AsRef<str>>(
    source: &dyn LtxDocumentSource,
    files: impl IntoIterator<Item = P>,
  ) -> LtxSchemeDeclarations {
    let mut declarations: LtxSchemeDeclarations = Default::default();
    // An entry point may include a file that another includes too.
    let mut checked_files: OrderedSet<String> = Default::default();

    for file in files {
      let entry: &str = file.as_ref();

      let resolved: LtxResolution =
        match LtxStandardDialect.resolve(entry, source, LtxResolveRequest::with_provenance()) {
          Ok(resolved) => resolved,
          Err(error) => {
            declarations
              .errors
              .push(LtxSchemeError::new_unreadable(entry, error.to_string()));

            continue;
          }
        };

      Self::absorb(&mut declarations, entry, &resolved.ltx, &resolved.provenance);

      for (_, section) in &resolved.ltx {
        let Some(origin) = section.get_origin() else {
          continue;
        };

        if !checked_files.insert(origin.into()) {
          continue;
        }

        // Resolving keeps the last of two fields with one name, so only the document shows both.
        match source.read_document(origin) {
          Ok(document) => declarations.errors.extend(
            document
              .iter()
              .flat_map(|document| Self::find_repeated_fields(entry, origin, document)),
          ),
          Err(error) => declarations
            .errors
            .push(LtxSchemeError::new_unreadable(entry, error.to_string())),
        }
      }
    }

    declarations
  }

  /// Parses the section schemes of one resolved scheme file.
  pub fn parse_from_ltx(ltx: &Ltx) -> LtxSchemeDeclarations {
    let mut declarations: LtxSchemeDeclarations = Default::default();

    Self::absorb(
      &mut declarations,
      &format_path_or(ltx.path.as_deref(), VIRTUAL_LTX_PATH).to_string(),
      ltx,
      &LtxProvenance::default(),
    );

    declarations
  }

  /// Adds the declarations of one scheme document, and their defects, to `declarations`.
  fn absorb(declarations: &mut LtxSchemeDeclarations, entry: &str, ltx: &Ltx, provenance: &LtxProvenance) {
    for (name, section) in ltx {
      let file: Option<&str> = section.get_origin();
      let new_error = |section: Option<&str>, field: Option<&str>, message: String| LtxSchemeError {
        entry: entry.into(),
        file: file.map(String::from),
        section: section.map(String::from),
        field: field.map(String::from),
        message,
        is_unreadable: false,
      };

      if name == ROOT_SECTION {
        declarations.errors.push(new_error(
          None,
          None,
          String::from("Fields above the first section belong to no scheme"),
        ));

        continue;
      }

      if !name.starts_with(LTX_SYMBOL_SCHEME) {
        declarations.errors.push(new_error(
          Some(name),
          None,
          format!("The name of a scheme must start with '{LTX_SYMBOL_SCHEME}'"),
        ));

        continue;
      }

      let declared: Option<&LtxSectionScheme> = declarations.schemes.get(name);

      // Two entry points may include one file, which declares its schemes once.
      if declared.is_some_and(|declared| declared.file.is_some() && declared.file.as_deref() == file) {
        continue;
      }

      let repeated: Option<LtxSchemeError> = declared.map(|declared| {
        new_error(
          Some(name),
          None,
          format!(
            "The scheme is declared in '{}' too",
            declared.file.as_deref().unwrap_or(VIRTUAL_LTX_PATH)
          ),
        )
      });
      let is_repeated: bool = repeated.is_some();

      declarations.errors.extend(repeated);

      let mut scheme: LtxSectionScheme = Self::parse_section_scheme(name, section, &mut |field, message| {
        // The scheme that writes an inherited field reports it.
        if !provenance.get(name, field).is_some_and(LtxFieldOrigin::is_inherited) {
          declarations.errors.push(new_error(Some(name), Some(field), message));
        }
      });

      if !is_repeated {
        scheme.file = file.map(String::from);
        declarations.schemes.insert(name.into(), scheme);
      }
    }
  }

  /// Parses the scheme a section declares, calling `on_error` for each field that is not a valid declaration.
  fn parse_section_scheme(
    section_name: &str,
    section: &Section,
    on_error: &mut dyn FnMut(&str, String),
  ) -> LtxSectionScheme {
    let mut scheme: LtxSectionScheme = LtxSectionScheme::new(section_name);

    // Every scheme accepts the `$scheme` field.
    scheme.fields.insert(
      LTX_SCHEME_FIELD.into(),
      LtxFieldScheme::new_with_type(section_name, LTX_SCHEME_FIELD, LtxFieldDataType::TypeString),
    );

    for (field_name, value) in section {
      if field_name == LTX_SCHEME_STRICT_FIELD {
        match value.parse::<bool>() {
          Ok(is_strict) => scheme.is_strict = is_strict,
          Err(_) => on_error(field_name, format!("Expected 'true' or 'false', got '{value}'")),
        }

        continue;
      }

      let data_type: LtxFieldDataType = LtxFieldDataType::from_field_data(value).unwrap_or_else(|message| {
        on_error(field_name, message);

        LtxFieldDataType::TypeAny
      });

      scheme.fields.insert(
        field_name.into(),
        LtxFieldScheme {
          // A list refuses an empty value, and nothing is known of a field whose type is invalid.
          is_array: data_type != LtxFieldDataType::TypeAny && LtxFieldDataType::is_field_data_array(value),
          is_optional: LtxFieldDataType::is_field_data_optional(value),
          name: field_name.into(),
          section: section_name.into(),
          data_type,
        },
      );
    }

    scheme
  }

  /// Returns an error for each field that a section of the document at `file` writes again.
  fn find_repeated_fields(entry: &str, file: &str, document: &LtxDocument) -> Vec<LtxSchemeError> {
    let mut errors: Vec<LtxSchemeError> = Vec::new();
    let mut section: Option<&str> = None;
    let mut written: HashMap<&str, u32> = Default::default();

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Section { name, .. } => {
          section = Some(name);
          written.clear();
        }
        LtxItemKind::Key { name, .. } => {
          // Fields above the first section are one defect already, whatever their names.
          if let Some(section) = section
            && let Some(first) = written.insert(name, item.span.line)
          {
            errors.push(LtxSchemeError {
              entry: entry.into(),
              file: Some(file.into()),
              section: Some(section.into()),
              field: Some(String::from(&**name)),
              message: format!("The field is declared twice, on lines {first} and {}", item.span.line),
              is_unreadable: false,
            });
          }
        }
        LtxItemKind::Comment { .. } | LtxItemKind::Include { .. } => {}
      }
    }

    errors
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::LtxSchemeParser;
  use crate::ltx::Ltx;
  use crate::scheme::{LtxFieldDataType, LtxSchemeDeclarations, LtxSchemeError, LtxSectionScheme};

  #[test]
  fn parses_dollar_strict_scheme_metadata() -> XrfResult {
    let declarations: LtxSchemeDeclarations =
      LtxSchemeParser::parse_from_ltx(&Ltx::read_from_str("[$test]\n$strict = true\n")?);
    let scheme: &LtxSectionScheme = &declarations.schemes["$test"];

    assert!(scheme.is_strict);
    assert!(!scheme.fields.contains_key("$strict"));
    assert!(declarations.errors.is_empty(), "{:?}", declarations.errors);

    Ok(())
  }

  #[test]
  fn a_defect_costs_only_the_declaration_it_is_in() -> XrfResult {
    let declarations: LtxSchemeDeclarations = LtxSchemeParser::parse_from_ltx(&Ltx::read_from_str(
      "[plain]\ncost = u32\n[$test]\n$strict = yes\ncost = u23[]\nweight = f32\n",
    )?);
    let scheme: &LtxSectionScheme = &declarations.schemes["$test"];
    let places: Vec<(Option<&str>, Option<&str>)> = declarations
      .errors
      .iter()
      .map(|error: &LtxSchemeError| (error.section.as_deref(), error.field.as_deref()))
      .collect();

    assert_eq!(
      places,
      [
        (Some("plain"), None),
        (Some("$test"), Some("$strict")),
        (Some("$test"), Some("cost")),
      ]
    );
    assert_eq!(declarations.schemes.len(), 1);
    assert!(!scheme.is_strict);
    assert_eq!(scheme.fields["cost"].data_type, LtxFieldDataType::TypeAny);
    assert!(!scheme.fields["cost"].is_array);
    assert_eq!(scheme.fields["weight"].data_type, LtxFieldDataType::TypeF32);
    assert!(declarations.is_complete());

    Ok(())
  }
}
