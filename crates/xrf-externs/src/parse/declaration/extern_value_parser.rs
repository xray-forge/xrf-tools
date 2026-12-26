use xrf_error::XrfResult;
use xrf_typescript::swc_ecma_ast::{Expr, MemberExpr, MemberProp, TsFnOrConstructorType, TsType};
use xrf_typescript::{TypeScriptFunctionSignature, TypeScriptSymbol, TypeScriptTypeRenderer};

use crate::manifest::{ExternCallable, ExternExport, ExternParameter, ExternValue};
use crate::parse::declaration::declaration_source::DeclarationSource;
use crate::parse::declaration::extern_js_doc::ExternJsDoc;
use crate::parse::declaration::extern_signature_parser::ExternSignatureParser;

/// Reads the contract of a value that an extern declaration publishes.
pub(crate) struct ExternValueParser<'a> {
  signature_parser: ExternSignatureParser<'a>,
  source: DeclarationSource<'a>,
}

impl<'a> ExternValueParser<'a> {
  /// Creates a parser for one declaration source.
  pub(crate) fn new(source: DeclarationSource<'a>) -> Self {
    Self {
      signature_parser: ExternSignatureParser::new(source),
      source,
    }
  }

  /// Reads the manifest entry of the value published as `export_name`, documented by `doc`.
  pub(crate) fn parse(&self, value: &Expr, export_name: &str, doc: ExternJsDoc) -> XrfResult<ExternExport> {
    match value {
      Expr::Paren(parenthesized) => self.parse(parenthesized.expr.as_ref(), export_name, doc),
      Expr::Arrow(arrow) => Ok(self.new_callable(self.signature_parser.parse_arrow(arrow)?, doc)),
      Expr::Ident(identifier) => match self.resolve_symbol(identifier.sym.as_ref())? {
        Some(TypeScriptSymbol::Callable(signature)) => Ok(self.new_callable(signature, doc)),
        Some(symbol) => Ok(self.new_value(symbol.type_name(), doc)),
        None => Err(self.source.invalid_value(value, export_name)),
      },
      Expr::Member(member) => match self.resolve_member_type(member)? {
        Some(type_name) => Ok(self.new_value(type_name, doc)),
        None => Err(self.source.invalid_value(value, export_name)),
      },
      Expr::TsAs(assertion) => match assertion.type_ann.as_ref() {
        TsType::TsFnOrConstructorType(TsFnOrConstructorType::TsFnType(function_type)) => {
          Ok(self.new_callable(self.signature_parser.parse_function_type(function_type)?, doc))
        }
        type_annotation => Ok(self.new_value(
          TypeScriptTypeRenderer::render_canonical(type_annotation, self.source.get_source_map()),
          doc,
        )),
      },
      _ => Err(self.source.invalid_value(value, export_name)),
    }
  }

  /// Resolves the declared contract of a name this source uses.
  fn resolve_symbol(&self, name: &str) -> XrfResult<Option<TypeScriptSymbol>> {
    self.source.symbol_resolver.resolve_symbol(self.source.parsed, name)
  }

  /// Resolves the type of a property read from a named object literal.
  fn resolve_member_type(&self, member: &MemberExpr) -> XrfResult<Option<String>> {
    let (Expr::Ident(object), MemberProp::Ident(property)) = (member.obj.as_ref(), &member.prop) else {
      return Ok(None);
    };

    self
      .source
      .symbol_resolver
      .resolve_member_type(self.source.parsed, object.sym.as_ref(), property.sym.as_ref())
  }

  /// Creates a callable extern of this source, giving each parameter its own description.
  fn new_callable(&self, signature: TypeScriptFunctionSignature, mut doc: ExternJsDoc) -> ExternExport {
    ExternExport::Callable(ExternCallable {
      params: signature
        .params
        .into_iter()
        .map(|parameter| ExternParameter {
          doc: doc.parameters.remove(&parameter.name),
          name: parameter.name,
          optional: parameter.optional.then_some(true),
          type_name: parameter.type_name,
        })
        .collect(),
      doc: doc.documentation,
      returns: signature.returns,
      source: self.source.file.path.clone(),
    })
  }

  /// Creates a value extern of this source.
  fn new_value(&self, type_name: String, doc: ExternJsDoc) -> ExternExport {
    ExternExport::Value(ExternValue {
      doc: doc.documentation,
      source: self.source.file.path.clone(),
      type_name,
    })
  }
}
