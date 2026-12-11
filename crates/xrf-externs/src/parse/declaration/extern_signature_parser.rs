use xrf_error::XrfResult;
use xrf_typescript::swc_common::Spanned;
use xrf_typescript::swc_ecma_ast::{ArrowExpr, Pat, TsFnParam, TsFnType};
use xrf_typescript::{TypeScriptFunctionParameter, TypeScriptFunctionSignature, TypeScriptTypeRenderer};

use crate::parse::declaration::declaration_source::DeclarationSource;

/// Reads the signature a callable extern states in its own declaration, refusing a parameter it cannot name: a
/// function found by reference keeps such a place as unreadable, but a declaration is there to be read.
pub(crate) struct ExternSignatureParser<'a> {
  source: DeclarationSource<'a>,
}

impl<'a> ExternSignatureParser<'a> {
  pub(crate) fn new(source: DeclarationSource<'a>) -> Self {
    Self { source }
  }

  /// The signature of an inline arrow function.
  pub(crate) fn parse_arrow(&self, arrow: &ArrowExpr) -> XrfResult<TypeScriptFunctionSignature> {
    Ok(TypeScriptFunctionSignature {
      params: arrow
        .params
        .iter()
        .map(|parameter| self.parse_parameter(parameter))
        .collect::<XrfResult<Vec<TypeScriptFunctionParameter>>>()?,
      returns: TypeScriptTypeRenderer::render_annotation(arrow.return_type.as_deref(), self.source.get_source_map()),
    })
  }

  /// The signature of a function type asserted on a value.
  pub(crate) fn parse_function_type(&self, function_type: &TsFnType) -> XrfResult<TypeScriptFunctionSignature> {
    let mut params: Vec<TypeScriptFunctionParameter> = Vec::with_capacity(function_type.params.len());

    for parameter in &function_type.params {
      let TsFnParam::Ident(binding) = parameter else {
        return Err(self.source.invalid_at(
          function_type.span.lo,
          "function type assertions must use named parameters",
        ));
      };

      params.push(TypeScriptFunctionParameter {
        name: binding.id.sym.to_string(),
        optional: binding.id.optional,
        type_name: TypeScriptTypeRenderer::render_annotation(binding.type_ann.as_deref(), self.source.get_source_map()),
      });
    }

    Ok(TypeScriptFunctionSignature {
      params,
      returns: TypeScriptTypeRenderer::render_canonical(&function_type.type_ann.type_ann, self.source.get_source_map()),
    })
  }

  /// One parameter of an inline arrow function.
  fn parse_parameter(&self, parameter: &Pat) -> XrfResult<TypeScriptFunctionParameter> {
    TypeScriptFunctionParameter::from_pattern(parameter, self.source.get_source_map()).ok_or_else(|| {
      let reason: &str = match parameter {
        Pat::Rest(_) => "rest parameters must use explicitly typed identifiers",
        Pat::Assign(_) => {
          "callable extern parameters with defaults must use explicitly typed identifiers or array patterns"
        }
        _ => "callable extern parameters must use explicitly typed identifiers or array patterns",
      };

      self.source.invalid_at(parameter.span().lo, reason)
    })
  }
}
