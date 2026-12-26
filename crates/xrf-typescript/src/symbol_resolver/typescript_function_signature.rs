use super::typescript_function_parameter::TypeScriptFunctionParameter;
use crate::swc_common::SourceMap;
use crate::swc_ecma_ast::{ArrowExpr, Function, Pat, TsTypeAnn};
use crate::typescript_type_renderer::TypeScriptTypeRenderer;

/// TypeScript signature of a resolved callable symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptFunctionSignature {
  pub params: Vec<TypeScriptFunctionParameter>,
  pub returns: String,
}

impl TypeScriptFunctionSignature {
  /// Reads the signature of a function declaration or expression.
  pub fn from_function(function: &Function, source_map: &SourceMap) -> Self {
    Self::new(
      function.params.iter().map(|parameter| &parameter.pat),
      function.return_type.as_deref(),
      source_map,
    )
  }

  /// Reads the signature of an arrow function.
  pub fn from_arrow(arrow: &ArrowExpr, source_map: &SourceMap) -> Self {
    Self::new(arrow.params.iter(), arrow.return_type.as_deref(), source_map)
  }

  /// Returns the signature as a TypeScript function type: `(name?: Type) => Returns`.
  pub fn type_name(&self) -> String {
    let params: Vec<String> = self.params.iter().map(TypeScriptFunctionParameter::contract).collect();

    format!("({}) => {}", params.join(", "), self.returns)
  }

  /// Creates a signature, keeping a placeholder for each parameter it cannot read.
  fn new<'a>(patterns: impl Iterator<Item = &'a Pat>, return_type: Option<&TsTypeAnn>, source_map: &SourceMap) -> Self {
    Self {
      params: patterns
        .map(|pattern| {
          TypeScriptFunctionParameter::from_pattern(pattern, source_map)
            .unwrap_or_else(TypeScriptFunctionParameter::new_unreadable)
        })
        .collect(),
      returns: TypeScriptTypeRenderer::render_annotation(return_type, source_map),
    }
  }
}
