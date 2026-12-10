use swc_common::{SourceMap, SourceMapper, Spanned};
use swc_ecma_ast::{
  Ident, Pat, TsEntityName, TsFnOrConstructorType, TsFnParam, TsFnType, TsImportType, TsKeywordTypeKind, TsLit,
  TsTupleElement, TsType, TsTypeAnn, TsTypeOperatorOp, TsTypeParamInstantiation, TsTypeQueryExpr,
  TsUnionOrIntersectionType,
};

/// Renders TypeScript type nodes as stable TypeScript-like text.
///
/// A supported node renders from the tree rather than the source, so two spellings of one type read the same: `T[]`
/// and `Array<T>` both as `Array<T>`, with every union and intersection parenthesized.
pub struct TypeScriptTypeRenderer;

impl TypeScriptTypeRenderer {
  /// What a type renders as where none is written, or where its source cannot be read back.
  pub const UNKNOWN: &'static str = "unknown";

  /// Render a type canonically, or as its source text, whitespace collapsed, where the tree holds unsupported syntax.
  ///
  /// The source keeps whole what the tree rendering has no text for, such as a type literal or a mapped type. A type
  /// whose source the map cannot give back renders as `unknown`.
  pub fn render_canonical(ts_type: &TsType, source_map: &SourceMap) -> String {
    if let Some(text) = Self::write(ts_type) {
      return text;
    }

    match source_map.span_to_snippet(ts_type.span()) {
      Ok(snippet) => snippet.split_whitespace().collect::<Vec<&str>>().join(" "),
      Err(error) => {
        log::warn!("Failed to read the source of a TypeScript type: {error:?}");

        String::from(Self::UNKNOWN)
      }
    }
  }

  /// Render an optional annotation canonically, `unknown` where none is written.
  pub fn render_annotation(annotation: Option<&TsTypeAnn>, source_map: &SourceMap) -> String {
    annotation.map_or_else(
      || String::from(Self::UNKNOWN),
      |annotation| Self::render_canonical(&annotation.type_ann, source_map),
    )
  }

  /// The text of one node, `None` where it or a node inside it is outside the supported syntax.
  fn write(ts_type: &TsType) -> Option<String> {
    Some(match ts_type {
      TsType::TsKeywordType(keyword_type) => String::from(Self::write_keyword(keyword_type.kind)),
      TsType::TsTypeRef(type_ref) => format!(
        "{}{}",
        Self::write_entity_name(&type_ref.type_name),
        Self::write_type_arguments(type_ref.type_params.as_deref())?
      ),
      TsType::TsArrayType(array_type) => format!("Array<{}>", Self::write(&array_type.elem_type)?),
      TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(union)) => {
        format!("({})", Self::write_joined(&union.types, " | ")?)
      }
      TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsIntersectionType(intersection)) => {
        format!("({})", Self::write_joined(&intersection.types, " & ")?)
      }
      TsType::TsLitType(literal_type) => Self::write_literal(&literal_type.lit)?,
      TsType::TsTypeOperator(type_operator) => {
        let operator: &str = match type_operator.op {
          TsTypeOperatorOp::KeyOf => "keyof",
          TsTypeOperatorOp::Unique => "unique",
          TsTypeOperatorOp::ReadOnly => "readonly",
        };

        format!("{operator} {}", Self::write(&type_operator.type_ann)?)
      }
      TsType::TsTypeQuery(type_query) => {
        let name: String = match &type_query.expr_name {
          TsTypeQueryExpr::TsEntityName(entity_name) => Self::write_entity_name(entity_name),
          TsTypeQueryExpr::Import(import_type) => Self::write_import(import_type)?,
        };

        format!(
          "typeof {name}{}",
          Self::write_type_arguments(type_query.type_args.as_deref())?
        )
      }
      TsType::TsFnOrConstructorType(TsFnOrConstructorType::TsFnType(function_type)) => {
        Self::write_function(function_type)?
      }
      TsType::TsTupleType(tuple_type) => {
        let elements: Vec<String> = tuple_type
          .elem_types
          .iter()
          .map(Self::write_tuple_element)
          .collect::<Option<Vec<String>>>()?;

        format!("[{}]", elements.join(", "))
      }
      TsType::TsOptionalType(optional_type) => format!("{}?", Self::write(&optional_type.type_ann)?),
      TsType::TsRestType(rest_type) => format!("...{}", Self::write(&rest_type.type_ann)?),
      TsType::TsParenthesizedType(parenthesized_type) => {
        let text: String = Self::write(&parenthesized_type.type_ann)?;

        match parenthesized_type.type_ann.as_ref() {
          // Written in its own parentheses already.
          TsType::TsUnionOrIntersectionType(_) | TsType::TsParenthesizedType(_) => text,
          _ => format!("({text})"),
        }
      }
      TsType::TsImportType(import_type) => Self::write_import(import_type)?,
      _ => return None,
    })
  }

  fn write_joined(types: &[Box<TsType>], separator: &str) -> Option<String> {
    Some(
      types
        .iter()
        .map(|ts_type| Self::write(ts_type))
        .collect::<Option<Vec<String>>>()?
        .join(separator),
    )
  }

  /// A tuple's element under its label where it has one: `name: T`, `name?: T` or `...name: T`.
  fn write_tuple_element(element: &TsTupleElement) -> Option<String> {
    let type_name: String = Self::write(&element.ty)?;

    match &element.label {
      None => Some(type_name),
      Some(Pat::Ident(label)) => Some(Self::write_named(&label.id, &type_name)),
      Some(Pat::Rest(rest)) => match rest.arg.as_ref() {
        Pat::Ident(label) => Some(format!("...{}", Self::write_named(&label.id, &type_name))),
        _ => None,
      },
      Some(_) => None,
    }
  }

  /// `name: Type`, or `name?: Type` for an optional one.
  fn write_named(name: &Ident, type_name: &str) -> String {
    format!("{}{}: {type_name}", name.sym, if name.optional { "?" } else { "" })
  }

  /// `<A, B>` for the arguments of a generic type, nothing for none.
  fn write_type_arguments(arguments: Option<&TsTypeParamInstantiation>) -> Option<String> {
    match arguments {
      Some(arguments) => Some(format!("<{}>", Self::write_joined(&arguments.params, ", ")?)),
      None => Some(String::new()),
    }
  }

  fn write_function(function_type: &TsFnType) -> Option<String> {
    // A generic function type's parameters are written in terms of its type parameters, which the text would drop.
    if function_type.type_params.is_some() {
      return None;
    }

    let params: Vec<String> = function_type
      .params
      .iter()
      .map(|parameter| match parameter {
        TsFnParam::Ident(binding) => Some(Self::write_named(
          &binding.id,
          &Self::write(&binding.type_ann.as_ref()?.type_ann)?,
        )),
        _ => None,
      })
      .collect::<Option<Vec<String>>>()?;

    Some(format!(
      "({}) => {}",
      params.join(", "),
      Self::write(&function_type.type_ann.type_ann)?
    ))
  }

  fn write_import(import_type: &TsImportType) -> Option<String> {
    let qualifier: String = import_type
      .qualifier
      .as_ref()
      .map(|qualifier| format!(".{}", Self::write_entity_name(qualifier)))
      .unwrap_or_default();

    Some(format!(
      "import({}){qualifier}{}",
      Self::quote(&import_type.arg.value.to_string_lossy()),
      Self::write_type_arguments(import_type.type_args.as_deref())?
    ))
  }

  fn write_entity_name(name: &TsEntityName) -> String {
    match name {
      TsEntityName::Ident(identifier) => identifier.sym.to_string(),
      TsEntityName::TsQualifiedName(qualified) => {
        format!("{}.{}", Self::write_entity_name(&qualified.left), qualified.right.sym)
      }
    }
  }

  fn write_literal(literal: &TsLit) -> Option<String> {
    Some(match literal {
      TsLit::Str(value) => Self::quote(&value.value.to_string_lossy()),
      TsLit::Bool(value) => value.value.to_string(),
      TsLit::Number(value) => value.value.to_string(),
      TsLit::BigInt(value) => format!("{}n", value.value),
      TsLit::Tpl(_) => return None,
    })
  }

  /// A string as a double-quoted TypeScript literal, whichever quotes the source used.
  fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
  }

  fn write_keyword(kind: TsKeywordTypeKind) -> &'static str {
    match kind {
      TsKeywordTypeKind::TsAnyKeyword => "any",
      TsKeywordTypeKind::TsUnknownKeyword => "unknown",
      TsKeywordTypeKind::TsStringKeyword => "string",
      TsKeywordTypeKind::TsNumberKeyword => "number",
      TsKeywordTypeKind::TsBooleanKeyword => "boolean",
      TsKeywordTypeKind::TsBigIntKeyword => "bigint",
      TsKeywordTypeKind::TsObjectKeyword => "object",
      TsKeywordTypeKind::TsSymbolKeyword => "symbol",
      TsKeywordTypeKind::TsVoidKeyword => "void",
      TsKeywordTypeKind::TsUndefinedKeyword => "undefined",
      TsKeywordTypeKind::TsNullKeyword => "null",
      TsKeywordTypeKind::TsNeverKeyword => "never",
      TsKeywordTypeKind::TsIntrinsicKeyword => "intrinsic",
    }
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use swc_ecma_ast::{Decl, ModuleDecl, ModuleItem, Program, TsType};
  use xrf_testing::GeneratedResources;

  use super::TypeScriptTypeRenderer;
  use crate::typescript_source::TypeScriptSource;

  /// Each exported type alias of `source`, rendered canonically.
  fn render(name: &str, source: &str) -> Vec<String> {
    let path: PathBuf = GeneratedResources::create_dir(&format!("typescript-type-renderer/{name}"))
      .unwrap()
      .join("types.ts");

    fs::write(&path, source).unwrap();

    let source: TypeScriptSource = TypeScriptSource::parse_file(&path).unwrap();
    let Program::Module(module) = &source.program else {
      panic!("Expected a module");
    };

    module
      .body
      .iter()
      .filter_map(|item| match item {
        ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(export)) => match &export.decl {
          Decl::TsTypeAlias(alias) => Some(alias.type_ann.as_ref()),
          _ => None,
        },
        _ => None,
      })
      .map(|ts_type: &TsType| TypeScriptTypeRenderer::render_canonical(ts_type, &source.source_map))
      .collect()
  }

  #[test]
  fn renders_one_spelling_for_equivalent_types() {
    let rendered = render(
      "equivalent",
      "export type A = string[];\nexport type B = Array<string>;\nexport type C = import('./x').Y<number>;",
    );

    assert_eq!(rendered[0], "Array<string>");
    assert_eq!(rendered[1], "Array<string>");
    assert_eq!(rendered[2], "import(\"./x\").Y<number>");
  }

  #[test]
  fn parenthesizes_a_union_once_however_it_is_written() {
    let rendered = render(
      "parentheses",
      "export type A = (string | number)[];\nexport type B = Array<string | number>;\nexport type C = (() => void)[];",
    );

    assert_eq!(rendered[0], "Array<(string | number)>");
    assert_eq!(rendered[1], "Array<(string | number)>");
    assert_eq!(rendered[2], "Array<(() => void)>");
  }

  #[test]
  fn keeps_the_labels_of_a_tuple() {
    let rendered = render(
      "labelled-tuple",
      "export type A = [name: string, count?: number, ...rest: string[]];\nexport type B = [string, number?, ...string[]];",
    );

    assert_eq!(rendered[0], "[name: string, count?: number, ...rest: Array<string>]");
    assert_eq!(rendered[1], "[string, number?, ...Array<string>]");
  }

  #[test]
  fn falls_back_to_the_source_for_unsupported_syntax_anywhere_in_a_type() {
    let rendered = render(
      "unsupported",
      "export type A = { id:   string } | null;\nexport type B = <T>(value: T) => T;\nexport type C = `a${string}`;",
    );

    assert_eq!(rendered[0], "{ id: string } | null");
    assert_eq!(rendered[1], "<T>(value: T) => T");
    assert_eq!(rendered[2], "`a${string}`");
  }

  #[test]
  fn escapes_quotes_in_string_literal_types() {
    let rendered = render("quotes", "export type A = 'say \"hi\"';");

    assert_eq!(rendered[0], "\"say \\\"hi\\\"\"");
  }
}
