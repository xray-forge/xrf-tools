use std::collections::BTreeMap;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_typescript::{TypeScriptSource, TypeScriptSymbolResolver};

use crate::manifest::{ExternExport, ExternManifest};
use crate::parse::declaration::{DeclarationSource, ExternDeclarationParser, ExternStatement};
use crate::parse::declaration_file::DeclarationFile;
use crate::parse::declaration_tree::DeclarationTree;
use crate::parse::parsed_extern::ParsedExtern;
use crate::parse::parsed_extern_manifest::ParsedExternManifest;

/// Parses TypeScript extern declarations into the canonical manifest model.
///
/// Source paths in the manifest are always relative to the declarations root.
pub struct ExternManifestParser;

impl ExternManifestParser {
  /// Scan `declarations_root` and parse every eligible TypeScript declaration.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the root or a source cannot be read, and an invalid error when a source does not parse,
  /// a declaration states no readable contract, or two declarations write over each other.
  pub fn parse_directory(declarations_root: &Path) -> XrfResult<ParsedExternManifest> {
    let mut statements: Vec<ExternStatement> = Vec::new();

    for file in &DeclarationTree::list_files(declarations_root)? {
      statements.extend(Self::parse_file(file)?);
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

  /// Every `extern(...)` call one source makes, in source order.
  fn parse_file(file: &DeclarationFile) -> XrfResult<Vec<ExternStatement>> {
    let parsed: TypeScriptSource = TypeScriptSource::parse_file(&file.location)?;
    let symbol_resolver: TypeScriptSymbolResolver = TypeScriptSymbolResolver::discover(
      file
        .location
        .parent()
        .expect("TypeScript source path has a parent directory"),
    )?;

    ExternDeclarationParser::new(DeclarationSource {
      file,
      parsed: &parsed,
      symbol_resolver: &symbol_resolver,
    })
    .parse()
  }

  /// Refuses a name declared twice, among declarations sorted by name.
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

  /// Refuses two calls of which the game would lose or fail one (`ExternStatement::writes_over`): the manifest would
  /// list both, and at most one of them reaches the game.
  ///
  /// Statements arrive file by file in path order and in source order within a file, which is the order one module
  /// runs them in.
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
