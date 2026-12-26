use xrf_error::XrfError;
use xrf_typescript::swc_common::{BytePos, SourceMap, SourceMapper, Span, Spanned};
use xrf_typescript::swc_ecma_ast::Expr;
use xrf_typescript::{TypeScriptSource, TypeScriptSymbolResolver};

use crate::parse::declaration_file::DeclarationFile;
use crate::parse::extern_source_location::ExternSourceLocation;

/// Parsed declaration source, with the locations and errors its parsers report.
#[derive(Clone, Copy)]
pub(crate) struct DeclarationSource<'a> {
  pub file: &'a DeclarationFile,
  pub parsed: &'a TypeScriptSource,
  /// Resolves the names used in this source.
  pub symbol_resolver: &'a TypeScriptSymbolResolver,
}

impl<'a> DeclarationSource<'a> {
  /// Returns the source location of a position, spanning its line alone.
  pub(crate) fn location(&self, position: BytePos) -> ExternSourceLocation {
    let location = self.get_source_map().lookup_char_pos(position);

    ExternSourceLocation {
      column: location.col.0 + 1,
      line: location.line,
      end_line: location.line,
      path: self.file.path.clone(),
    }
  }

  /// Returns the source location of a span, covering all its lines.
  pub(crate) fn span_location(&self, span: Span) -> ExternSourceLocation {
    ExternSourceLocation {
      end_line: self.get_source_map().lookup_char_pos(span.hi).line,
      ..self.location(span.lo)
    }
  }

  /// Returns an error for a declaration that cannot be read, at the position where it goes wrong.
  pub(crate) fn invalid_at(&self, position: BytePos, reason: &str) -> XrfError {
    XrfError::invalid(format!(
      "Invalid extern declaration at {}: {reason}.",
      self.location(position)
    ))
  }

  /// Returns an error for a value without a readable contract, suggesting what to write instead.
  pub(crate) fn invalid_value(&self, value: &Expr, export_name: &str) -> XrfError {
    let expression: String = self
      .get_source_map()
      .span_to_snippet(value.span())
      .unwrap_or_else(|_| String::from("<unavailable>"));
    let reason: String = match value {
      Expr::Ident(identifier) => format!(
        "function reference `{}` for extern '{export_name}' needs a type; write `{expression} as (arg: Type) => \
         ReturnType` or wrap it in an arrow function",
        identifier.sym,
      ),
      _ => format!(
        "extern '{export_name}' uses unsupported expression `{expression}`; use an arrow function or a `value as Type` \
         assertion",
      ),
    };

    self.invalid_at(value.span().lo, &reason)
  }

  pub(crate) fn get_source_map(&self) -> &'a SourceMap {
    &self.parsed.source_map
  }
}
