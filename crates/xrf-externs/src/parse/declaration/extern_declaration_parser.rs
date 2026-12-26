use xrf_error::XrfResult;
use xrf_typescript::swc_common::{BytePos, Spanned};
use xrf_typescript::swc_ecma_ast::{
  Callee, Expr, ExprOrSpread, Lit, ModuleItem, ObjectLit, Program, Prop, PropName, Stmt,
};

use crate::parse::declaration::declaration_source::DeclarationSource;
use crate::parse::declaration::extern_js_doc::ExternJsDoc;
use crate::parse::declaration::extern_statement::ExternStatement;
use crate::parse::declaration::extern_value_parser::ExternValueParser;
use crate::parse::extern_source_location::ExternSourceLocation;
use crate::parse::parsed_extern::ParsedExtern;

/// Reads the extern declarations of one parsed TypeScript source.
pub(crate) struct ExternDeclarationParser<'a> {
  source: DeclarationSource<'a>,
  value_parser: ExternValueParser<'a>,
}

impl<'a> ExternDeclarationParser<'a> {
  /// Name of the function a declaration calls, `extern` of `xray16/lib`.
  pub(crate) const CALLEE: &'static str = "extern";

  /// Creates a parser for one declaration source.
  pub(crate) fn new(source: DeclarationSource<'a>) -> Self {
    Self {
      source,
      value_parser: ExternValueParser::new(source),
    }
  }

  /// Returns every top-level `extern(...)` call of the source, in source order.
  pub(crate) fn parse(&self) -> XrfResult<Vec<ExternStatement>> {
    let statements: Vec<&Stmt> = match &self.source.parsed.program {
      Program::Module(module) => module
        .body
        .iter()
        .filter_map(|item| match item {
          ModuleItem::Stmt(statement) => Some(statement),
          ModuleItem::ModuleDecl(_) => None,
        })
        .collect(),
      Program::Script(script) => script.body.iter().collect(),
    };
    let mut declarations: Vec<ExternStatement> = Vec::new();

    for statement in statements {
      if let Some(declaration) = self.parse_statement(statement)? {
        declarations.push(declaration);
      }
    }

    Ok(declarations)
  }

  /// Reads the call a statement makes, or returns `None` when it is not an `extern(...)` call.
  fn parse_statement(&self, statement: &Stmt) -> XrfResult<Option<ExternStatement>> {
    let Stmt::Expr(statement) = statement else {
      return Ok(None);
    };
    let Expr::Call(call) = statement.expr.as_ref() else {
      return Ok(None);
    };

    if !Self::is_extern_callee(&call.callee) {
      return Ok(None);
    }

    if call.args.len() != 2 {
      return Err(self.source.invalid_at(
        statement.span.lo,
        "expected a literal name and exactly one exported value",
      ));
    }

    let key: String = Self::get_string_argument(&call.args[0]).ok_or_else(|| {
      self
        .source
        .invalid_at(call.args[0].expr.span().lo, "extern names must be string literals")
    })?;
    let doc: ExternJsDoc = self.read_doc(statement.span.lo);
    let location: ExternSourceLocation = self.source.span_location(statement.span);
    let is_table: bool = matches!(call.args[1].expr.as_ref(), Expr::Object(_));
    let externs: Vec<ParsedExtern> = match call.args[1].expr.as_ref() {
      Expr::Object(object) => self.parse_object(&key, object, &doc)?,
      value => vec![ParsedExtern {
        export: self.value_parser.parse(value, &key, doc)?,
        location: location.clone(),
        name: key.clone(),
      }],
    };

    Ok(Some(ExternStatement {
      key,
      location,
      is_table,
      externs,
    }))
  }

  /// Reads each named property of an object-form declaration.
  fn parse_object(&self, key: &str, object: &ObjectLit, doc: &ExternJsDoc) -> XrfResult<Vec<ParsedExtern>> {
    let mut externs: Vec<ParsedExtern> = Vec::with_capacity(object.props.len());

    for property in &object.props {
      let Some(Prop::KeyValue(property)) = property.as_prop().map(Box::as_ref) else {
        return Err(
          self
            .source
            .invalid_at(property.span().lo, "object externs must contain property assignments"),
        );
      };
      let property_name: String = Self::get_property_name(&property.key).ok_or_else(|| {
        self.source.invalid_at(
          property.key.span().lo,
          "object extern property names must be identifiers or string literals",
        )
      })?;
      let name: String = format!("{key}.{property_name}");

      externs.push(ParsedExtern {
        export: self.value_parser.parse(
          property.value.as_ref(),
          &name,
          self.read_doc(property.span().lo).or_inherit(doc),
        )?,
        location: self.source.span_location(property.span()),
        name,
      });
    }

    Ok(externs)
  }

  /// Reads the JSDoc block above a position of this source.
  fn read_doc(&self, position: BytePos) -> ExternJsDoc {
    ExternJsDoc::read(&self.source.parsed.comments, position)
  }

  /// Returns whether a call names `extern` itself, unqualified.
  fn is_extern_callee(callee: &Callee) -> bool {
    let Callee::Expr(callee) = callee else {
      return false;
    };

    matches!(callee.as_ref(), Expr::Ident(identifier) if identifier.sym == *Self::CALLEE)
  }

  /// Returns the value of a string literal argument.
  fn get_string_argument(argument: &ExprOrSpread) -> Option<String> {
    let Expr::Lit(Lit::Str(literal)) = argument.expr.as_ref() else {
      return None;
    };

    Some(literal.value.to_string_lossy().to_string())
  }

  /// Returns the name of an object property, which must be an identifier or a string literal.
  fn get_property_name(name: &PropName) -> Option<String> {
    match name {
      PropName::Ident(value) => Some(value.sym.to_string()),
      PropName::Str(value) => Some(value.value.to_string_lossy().to_string()),
      _ => None,
    }
  }
}
