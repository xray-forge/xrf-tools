use std::collections::BTreeMap;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_typescript::swc_common::SourceMap;
use xrf_typescript::swc_common::sync::Lrc;
use xrf_typescript::swc_ecma_ast::{Decl, ModuleDecl, ModuleItem, Pat, Program};
use xrf_typescript::{TypeScriptNodeRenderer, TypeScriptSource};

use crate::render::GeneratedMirror;
use crate::typescript::DeclarationNormalizer;
use crate::verify::SurfaceDrift;

/// Every exported declaration of a mirror, keyed by `<directory>/<file>::<exported name>`.
pub(crate) struct Surface {
  declarations: BTreeMap<String, String>,
}

impl Surface {
  /// Reads every exported declaration of `mirror` into its canonical form.
  ///
  /// # Errors
  ///
  /// When a module does not parse as a TypeScript module.
  pub(crate) fn read(mirror: &GeneratedMirror) -> XrfResult<Self> {
    let mut surface: Self = Self {
      declarations: BTreeMap::new(),
    };

    for (module, source) in &mirror.modules {
      surface.read_module(module, source)?;
    }

    Ok(surface)
  }

  /// How this surface differs from a freshly generated one.
  pub(crate) fn compare_to(&self, generated: &Self) -> SurfaceDrift {
    SurfaceDrift {
      removed: self
        .declarations
        .keys()
        .filter(|key| !generated.declarations.contains_key(*key))
        .cloned()
        .collect(),
      changed: self
        .declarations
        .iter()
        .filter(|(key, declaration)| {
          generated
            .declarations
            .get(*key)
            .is_some_and(|fresh| fresh != *declaration)
        })
        .map(|(key, _)| key.clone())
        .collect(),
      added: generated
        .declarations
        .keys()
        .filter(|key| !self.declarations.contains_key(*key))
        .cloned()
        .collect(),
    }
  }

  /// Reads one module, canonicalizing each exported declaration.
  fn read_module(&mut self, module: &str, source: &str) -> XrfResult {
    let source: TypeScriptSource = TypeScriptSource::parse_text(Path::new(module), source)?;

    let Program::Module(parsed) = &source.program else {
      return Err(XrfError::invalid(format!(
        "Bindings module {module} did not parse as a module"
      )));
    };

    for item in &parsed.body {
      let ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(export)) = item else {
        continue;
      };

      let declaration: String = Self::canonicalize(item, &source.source_map)?;

      for name in Self::list_names(&export.decl) {
        self
          .declarations
          .insert(format!("{module}::{name}"), declaration.clone());
      }
    }

    Ok(())
  }

  /// Names an export declaration introduces, which is what a frontend module imports it by.
  fn list_names(declaration: &Decl) -> Vec<String> {
    match declaration {
      Decl::Class(declared) => vec![declared.ident.sym.to_string()],
      Decl::Fn(declared) => vec![declared.ident.sym.to_string()],
      Decl::TsEnum(declared) => vec![declared.id.sym.to_string()],
      Decl::TsInterface(declared) => vec![declared.id.sym.to_string()],
      Decl::TsTypeAlias(declared) => vec![declared.id.sym.to_string()],
      Decl::Var(declared) => declared
        .decls
        .iter()
        .filter_map(|declarator| match &declarator.name {
          Pat::Ident(binding) => Some(binding.id.sym.to_string()),
          _ => None,
        })
        .collect(),
      // A declaration binding no importable name contributes nothing to compare.
      _ => Vec::new(),
    }
  }

  /// Canonical text of one declaration, with comments and layout removed.
  ///
  /// Normalizing first is what makes the rendering answer only to shape: the frontend toolchain rewrites
  /// syntax as well as whitespace, so two spellings of one type reach here as different trees.
  fn canonicalize(item: &ModuleItem, source_map: &Lrc<SourceMap>) -> XrfResult<String> {
    let mut normalized: ModuleItem = item.clone();

    DeclarationNormalizer::normalize(&mut normalized, source_map)?;

    TypeScriptNodeRenderer::render(&normalized, source_map)
      .map_err(|error| XrfError::serialization(format!("Failed to render a bindings declaration: {error}")))
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::render::GeneratedMirror;
  use crate::verify::{Surface, SurfaceDrift};

  /// The surface of a mirror whose one type module holds `source`.
  fn read(source: &str) -> XrfResult<Surface> {
    let mut mirror: GeneratedMirror = GeneratedMirror::default();

    mirror.insert(GeneratedMirror::TYPES_DIRECTORY, "xrf-fixture", source);

    Surface::read(&mirror)
  }

  #[test]
  fn reads_an_exported_constant_and_breaks_on_its_value() -> XrfResult {
    let committed: Surface = read("export const LIMIT: number = 4;\n")?;
    let documented: Surface = read("/** The most. */\nexport const LIMIT: number = 4;\n")?;
    let changed: SurfaceDrift = committed.compare_to(&read("export const LIMIT: number = 8;\n")?);

    assert!(!committed.compare_to(&documented).is_breaking());
    assert_eq!(changed.changed, ["types/xrf-fixture.ts::LIMIT"]);
    assert!(changed.is_breaking());

    Ok(())
  }

  // The generator writes an array constant's type as `Entry[]`, which the formatter rewrites as `Array<Entry>`.
  #[test]
  fn reads_an_array_constant_alike_in_both_spellings_of_its_type() -> XrfResult {
    let committed: Surface = read("export const KINDS: Array<Entry> = [\n  {\n    kind: \"props\",\n  },\n];\n")?;
    let fresh: Surface = read("export const KINDS: Entry[] = [{ kind: \"props\" }];\n")?;
    let retyped: SurfaceDrift =
      committed.compare_to(&read("export const KINDS: Array<Other> = [{ kind: \"props\" }];\n")?);

    assert!(!committed.compare_to(&fresh).is_breaking());
    assert_eq!(retyped.changed, ["types/xrf-fixture.ts::KINDS"]);

    Ok(())
  }

  #[test]
  fn reads_a_union_of_shapes_alike_in_any_order_and_breaks_on_a_shape() -> XrfResult {
    let committed: Surface =
      read("export type Setting = { kind: \"flag\" } | { kind: \"number\"; value: Array<{ a: string }> };\n")?;
    let reordered: Surface =
      read("export type Setting = { kind: \"number\"; value: { a: string }[] } | { kind: \"flag\" };\n")?;
    let tags: Surface = read("export type Tag = { kind: \"a\" } | { kind: \"b\" };\n")?;
    let tags_reordered: Surface = read("export type Tag = { kind: \"b\" } | { kind: \"a\" };\n")?;
    let tags_changed: Surface = read("export type Tag = { kind: \"b\" } | { kind: \"c\" };\n")?;

    assert!(!committed.compare_to(&reordered).is_breaking());
    assert!(!tags.compare_to(&tags_reordered).is_breaking());
    assert!(tags.compare_to(&tags_changed).is_breaking());

    Ok(())
  }

  #[test]
  fn refuses_a_module_that_does_not_parse_rather_than_panicking() {
    let error: String = read("export const = ;\n")
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default();

    assert!(
      error.contains("Failed to parse TypeScript types/xrf-fixture.ts:3:14"),
      "{error}"
    );
  }
}
