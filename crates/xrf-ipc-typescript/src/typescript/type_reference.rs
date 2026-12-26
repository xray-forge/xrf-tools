use std::ops::Range;
use std::path::Path;

use xrf_error::XrfResult;
use xrf_typescript::TypeScriptSource;
use xrf_typescript::swc_common::SourceMap;
use xrf_typescript::swc_ecma_ast::{ArrowExpr, TsEntityName};
use xrf_typescript::swc_ecma_visit::{Visit, VisitWith};

/// Reference to a type by name in a generated source, used to find the imports Specta does not report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TypeReference {
  pub name: String,
  /// Byte range of the name in the source.
  pub range: Range<usize>,
}

impl TypeReference {
  /// Lists every type reference in `source`, in source order; `module` names the source in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when `source` does not parse as TypeScript.
  pub(crate) fn list(module: &str, source: &str) -> XrfResult<Vec<Self>> {
    let parsed: TypeScriptSource = TypeScriptSource::parse_text(Path::new(module), source)?;
    let mut visitor: TypeReferenceVisitor<'_> = TypeReferenceVisitor::new(&parsed.source_map);

    parsed.program.visit_with(&mut visitor);

    Ok(visitor.into_references())
  }

  /// Lists the type references in the parameters of the arrow functions of `source`, in source order.
  ///
  /// # Errors
  ///
  /// Returns an error when `source` does not parse as TypeScript.
  pub(crate) fn list_in_parameters(module: &str, source: &str) -> XrfResult<Vec<Self>> {
    let parsed: TypeScriptSource = TypeScriptSource::parse_text(Path::new(module), source)?;
    let mut visitor: ParameterVisitor<'_> = ParameterVisitor(TypeReferenceVisitor::new(&parsed.source_map));

    parsed.program.visit_with(&mut visitor);

    Ok(visitor.0.into_references())
  }
}

/// Collects the type references of every node it visits.
struct TypeReferenceVisitor<'a> {
  source_map: &'a SourceMap,
  references: Vec<TypeReference>,
}

impl<'a> TypeReferenceVisitor<'a> {
  fn new(source_map: &'a SourceMap) -> Self {
    Self {
      source_map,
      references: Vec::new(),
    }
  }

  /// Returns the references sorted into source order, since an arrow's return type is visited after its body.
  fn into_references(mut self) -> Vec<TypeReference> {
    self.references.sort_by_key(|reference| reference.range.start);
    self.references
  }
}

impl Visit for TypeReferenceVisitor<'_> {
  // Visits the name and not the whole reference, so member names (`EShape.BOX`) and type queries are found too.
  fn visit_ts_entity_name(&mut self, entity: &TsEntityName) {
    if let TsEntityName::Ident(name) = entity {
      let start: usize = self.source_map.lookup_byte_offset(name.span.lo).pos.0 as usize;

      self.references.push(TypeReference {
        name: name.sym.to_string(),
        range: start..start + name.sym.len(),
      });
    }

    entity.visit_children_with(self);
  }
}

/// Passes only the parameters of each arrow function to the visitor it wraps.
struct ParameterVisitor<'a>(TypeReferenceVisitor<'a>);

impl Visit for ParameterVisitor<'_> {
  fn visit_arrow_expr(&mut self, arrow: &ArrowExpr) {
    arrow.params.visit_with(&mut self.0);
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::TypeReference;

  const SOURCE: &str = "/** Answers a Shape, or \"Other\". */\n\
                        export type Pair = { Shape: Shape; text: \"Shape\" | `${EShape}`; list?: Array<Sphere> };\n\
                        export const read = { at: (shape: Shape): Box => call<Sphere>(Shape.ONE, { shape }) };\n";

  fn list_names(references: Vec<TypeReference>) -> Vec<String> {
    references.into_iter().map(|reference| reference.name).collect()
  }

  #[test]
  fn lists_the_types_referred_to_and_neither_prose_nor_names_nor_values() -> XrfResult {
    let references: Vec<TypeReference> = TypeReference::list("fixture.ts", SOURCE)?;

    for reference in &references {
      assert_eq!(SOURCE[reference.range.clone()], reference.name);
    }

    assert_eq!(
      list_names(references),
      ["Shape", "EShape", "Array", "Sphere", "Shape", "Box", "Sphere"]
    );

    Ok(())
  }

  #[test]
  fn lists_the_types_of_parameters_alone() -> XrfResult {
    assert_eq!(
      list_names(TypeReference::list_in_parameters("fixture.ts", SOURCE)?),
      ["Shape"]
    );

    Ok(())
  }

  #[test]
  fn lists_the_type_a_member_or_a_type_query_is_read_off() -> XrfResult {
    assert_eq!(
      list_names(TypeReference::list(
        "fixture.ts",
        "export const read = { at: (shape: EShape.BOX, box: typeof defaults): void => null };\n"
      )?),
      ["EShape", "defaults"]
    );

    Ok(())
  }

  #[test]
  fn names_the_module_that_does_not_parse() {
    let error: String = TypeReference::list("commands/fixture.ts", "export const = ;")
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default();

    assert!(error.contains("commands/fixture.ts:1:14"), "{error}");
  }
}
