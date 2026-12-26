use std::path::Path;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_typescript::{TypeScriptSource, TypeScriptSymbolResolver};

use crate::manifest::{ExternExport, ExternManifest};
use crate::parse::declaration::{DeclarationSource, ExternDeclarationParser, ExternStatement};
use crate::parse::declaration_file::DeclarationFile;
use crate::parse::declaration_tree::DeclarationTree;
use crate::parse::parsed_extern::ParsedExtern;
use crate::parse::parsed_extern_manifest::ParsedExternManifest;

/// Parses TypeScript extern declarations into a manifest, with source paths relative to the declarations root.
pub struct ExternManifestParser;

impl ExternManifestParser {
  /// Scans `declarations_root` and parses every eligible TypeScript source.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the root or a source cannot be read, and an invalid error when a source does not parse, a
  /// declaration has no readable contract, or two declarations write over each other.
  pub fn parse_directory(declarations_root: &Path) -> XrfResult<ParsedExternManifest> {
    let files: Vec<DeclarationFile> = DeclarationTree::list_files(declarations_root)?;
    let mut statements: Vec<ExternStatement> = Vec::new();
    // One per directory, since its sources all belong to the same TypeScript project.
    let mut symbol_resolvers: BTreeMap<&Path, TypeScriptSymbolResolver> = BTreeMap::new();

    for file in &files {
      let parsed: TypeScriptSource = TypeScriptSource::parse_text(&file.location, &file.text)?;
      let directory: &Path = file
        .location
        .parent()
        .expect("TypeScript source path has a parent directory");

      if !symbol_resolvers.contains_key(directory) {
        symbol_resolvers.insert(directory, TypeScriptSymbolResolver::discover(directory)?);
      }

      statements.extend(
        ExternDeclarationParser::new(DeclarationSource {
          file,
          parsed: &parsed,
          symbol_resolver: &symbol_resolvers[directory],
        })
        .parse()?,
      );
    }

    let mut parsed: Vec<ParsedExtern> = statements
      .iter()
      .flat_map(|statement| statement.externs.iter().cloned())
      .collect();

    parsed.sort_by(|left, right| left.name.cmp(&right.name));

    Self::check_duplicates(&parsed)?;
    Self::check_overlaps(&statements)?;

    let exports: BTreeMap<String, ExternExport> = parsed
      .iter()
      .map(|declaration| (declaration.name.clone(), declaration.export.clone()))
      .collect();

    Ok(ParsedExternManifest {
      manifest: ExternManifest { exports },
      parsed,
    })
  }

  /// Refuses a name declared twice; the declarations must be sorted by name.
  fn check_duplicates(parsed: &[ParsedExtern]) -> XrfResult {
    for pair in parsed.windows(2) {
      if pair[0].name == pair[1].name {
        return Err(XrfError::invalid(format!(
          "Duplicate extern '{}' declared at {} and {}.",
          pair[0].name, pair[0].location, pair[1].location,
        )));
      }
    }

    Ok(())
  }

  /// Refuses two calls when the game would lose or fail one of them (`ExternStatement::writes_over`).
  ///
  /// Statements must be in path order and, within a file, in source order, which is the order a module runs them in.
  fn check_overlaps(statements: &[ExternStatement]) -> XrfResult {
    for (index, earlier) in statements.iter().enumerate() {
      for later in &statements[index + 1..] {
        if !earlier.writes_over(later) {
          continue;
        }

        let (outer, inner) = if earlier.key.len() <= later.key.len() {
          (earlier, later)
        } else {
          (later, earlier)
        };

        return Err(XrfError::invalid(format!(
          "Extern '{}' at {} writes over extern '{}' at {}: each assigns its whole key, so the game keeps whichever \
           runs last, and a call into a value that is not a table fails.",
          inner.key, inner.location, outer.key, outer.location,
        )));
      }
    }

    Ok(())
  }
}
