use xrf_ltx::{
  LTX_SCHEME_FIELD, LTX_SYMBOL_ANY, LtxFieldScheme, LtxResolution, LtxSectionScheme, LtxSectionSchemes, Section,
};

use crate::resolved::{LtxResolvedField, LtxResolvedFieldOrigin};
use crate::scheme::{LtxSchemeFieldDeclaration, LtxSchemeFieldReport, LtxSectionSchemeReport};

/// Measures a resolved section against its scheme, for [`crate::LtxRootReader`].
pub(crate) struct LtxSchemeReader {}

impl LtxSchemeReader {
  /// Returns how a section measures against its scheme, or `None` when the root does not hold the section.
  pub(crate) fn read_section_scheme(
    entry: &str,
    resolution: &LtxResolution,
    declarations: Option<&LtxSectionSchemes>,
    name: &str,
  ) -> Option<LtxSectionSchemeReport> {
    let section: &Section = resolution.ltx.section(name)?;
    let scheme: Option<&str> = section.get(LTX_SCHEME_FIELD);
    let declaration: Option<&LtxSectionScheme> = scheme
      .zip(declarations)
      .and_then(|(scheme, declarations)| declarations.get(scheme));

    Some(LtxSectionSchemeReport {
      entry: String::from(entry),
      fields: Self::read_fields(resolution, name, section, declaration),
      inherited_from: Self::read_binding_owner(resolution, name),
      is_declared: declaration.is_some(),
      is_strict: declaration.is_some_and(|declaration| declaration.is_strict),
      scheme: scheme.map(String::from),
      section: String::from(name),
    })
  }

  /// Returns every field the scheme declares, then the remaining fields the section holds.
  fn read_fields(
    resolution: &LtxResolution,
    name: &str,
    section: &Section,
    declaration: Option<&LtxSectionScheme>,
  ) -> Vec<LtxSchemeFieldReport> {
    let mut fields: Vec<LtxSchemeFieldReport> = Vec::new();

    if let Some(declaration) = declaration {
      for (field, declared) in &declaration.fields {
        // The catch-all is not a field of its own; it is reported on each row it types.
        if field == LTX_SYMBOL_ANY {
          continue;
        }

        fields.push(LtxSchemeFieldReport {
          declared: Some(LtxSchemeFieldDeclaration::of_named(declared)),
          resolved: Self::find_resolved(resolution, name, section, field),
          name: String::from(field),
        });
      }
    }

    let any: Option<&LtxFieldScheme> = declaration.and_then(|declaration| declaration.fields.get(LTX_SYMBOL_ANY));

    for (field, _) in section {
      if declaration.is_some_and(|declaration| declaration.fields.contains_key(field)) {
        continue;
      }

      fields.push(LtxSchemeFieldReport {
        declared: any.map(LtxSchemeFieldDeclaration::of_any),
        resolved: Self::find_resolved(resolution, name, section, field),
        name: String::from(field),
      });
    }

    fields
  }

  /// Returns the ancestor that writes the section's `$scheme`, or `None` when it is not inherited.
  fn read_binding_owner(resolution: &LtxResolution, name: &str) -> Option<String> {
    match resolution.get_origin(name, LTX_SCHEME_FIELD).into() {
      LtxResolvedFieldOrigin::Inherited { section, .. } => Some(section),
      _ => None,
    }
  }

  /// Returns the section's value for one field, with its origin.
  fn find_resolved(resolution: &LtxResolution, name: &str, section: &Section, field: &str) -> Option<LtxResolvedField> {
    section.get(field).map(|value| LtxResolvedField {
      key: String::from(field),
      origin: resolution.get_origin(name, field).into(),
      value: String::from(value),
    })
  }
}
