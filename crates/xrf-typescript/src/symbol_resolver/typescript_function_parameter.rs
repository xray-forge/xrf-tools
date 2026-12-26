use crate::swc_common::{SourceMap, SourceMapper, Span};
use crate::swc_ecma_ast::{Pat, TsTypeAnn};
use crate::typescript_type_renderer::TypeScriptTypeRenderer;

/// Parameter of a resolved TypeScript function signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptFunctionParameter {
  pub name: String,
  pub optional: bool,
  pub type_name: String,
}

impl TypeScriptFunctionParameter {
  /// Name given to a parameter whose pattern cannot be read.
  pub const PATTERN_NAME: &'static str = "[parameter]";

  /// Reads an identifier, an array pattern named as written, a rest identifier, or either of the first two with a
  /// default, which makes it optional; returns `None` for any other pattern.
  ///
  /// A rest parameter has the type of its annotation, the array it collects.
  pub fn from_pattern(pattern: &Pat, source_map: &SourceMap) -> Option<Self> {
    let (name, annotation, optional): (String, Option<&TsTypeAnn>, bool) = match pattern {
      Pat::Ident(binding) => (
        binding.id.sym.to_string(),
        binding.type_ann.as_deref(),
        binding.id.optional,
      ),
      Pat::Array(array) => (
        Self::read_pattern_name(array.span, source_map),
        array.type_ann.as_deref(),
        array.optional,
      ),
      // SWC holds a rest parameter's annotation on the rest pattern, not on its identifier.
      Pat::Rest(rest) => {
        let Pat::Ident(binding) = rest.arg.as_ref() else {
          return None;
        };

        (
          binding.id.sym.to_string(),
          rest.type_ann.as_deref().or(binding.type_ann.as_deref()),
          false,
        )
      }
      Pat::Assign(assign) => match assign.left.as_ref() {
        Pat::Ident(binding) => (binding.id.sym.to_string(), binding.type_ann.as_deref(), true),
        Pat::Array(array) => (
          Self::read_pattern_name(array.span, source_map),
          array.type_ann.as_deref(),
          true,
        ),
        _ => return None,
      },
      _ => return None,
    };

    Some(Self {
      name,
      optional,
      type_name: TypeScriptTypeRenderer::render_annotation(annotation, source_map),
    })
  }

  /// Creates a parameter for an unreadable pattern: `[parameter]` of type `unknown`.
  pub fn new_unreadable() -> Self {
    Self {
      name: String::from(Self::PATTERN_NAME),
      optional: false,
      type_name: String::from(TypeScriptTypeRenderer::UNKNOWN),
    }
  }

  /// Returns the parameter as a signature writes it: `name?: Type`.
  pub fn contract(&self) -> String {
    format!(
      "{}{}: {}",
      self.name,
      if self.optional { "?" } else { "" },
      self.type_name
    )
  }

  /// Returns a destructured parameter's pattern as written, up to its type annotation.
  fn read_pattern_name(span: Span, source_map: &SourceMap) -> String {
    let Ok(snippet) = source_map.span_to_snippet(span) else {
      return String::from(Self::PATTERN_NAME);
    };
    let mut nesting: usize = 0;

    for (index, character) in snippet.char_indices() {
      match character {
        '[' | '(' | '{' => nesting += 1,
        ']' | ')' | '}' => nesting = nesting.saturating_sub(1),
        ':' if nesting == 0 => return snippet[..index].trim_end().into(),
        _ => {}
      }
    }

    snippet.trim_end().into()
  }
}
