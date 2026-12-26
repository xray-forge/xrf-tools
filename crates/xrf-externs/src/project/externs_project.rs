use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::manifest::ExternManifest;
use crate::parse::{ExternManifestParser, ParsedExternManifest};
use crate::project::descriptor::{ExternDescriptor, ExternSourceDescriptor};
use crate::project::extern_source_content::ExternSourceContent;

/// Parsed externs with the root they came from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternsProject {
  pub root: PathBuf,
  pub declarations: Vec<ExternDescriptor>,
  /// Manifest from the same parse, so the file `xrf-cli externs export` writes can be published without reading the
  /// tree again.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub manifest: ExternManifest,
}

impl ExternsProject {
  /// Parses every extern under `root`, sorted by name.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`ExternManifestParser::parse_directory`] refuses.
  pub fn open(root: &Path) -> XrfResult<Self> {
    let ParsedExternManifest { manifest, parsed } = ExternManifestParser::parse_directory(root)?;

    Ok(Self {
      root: root.to_path_buf(),
      declarations: parsed.into_iter().map(ExternDescriptor::from).collect(),
      manifest,
    })
  }

  /// Reads the source text that declares one extern.
  ///
  /// Takes a name rather than a path, so a caller can read only files this project parsed.
  pub fn read_declaration_source(&self, name: &str) -> XrfResult<ExternSourceContent> {
    let declaration: &ExternDescriptor = self
      .declarations
      .iter()
      .find(|declaration: &&ExternDescriptor| declaration.name == name)
      .ok_or_else(|| XrfError::not_found(format!("Export '{name}' is not part of this project.")))?;

    let source: &ExternSourceDescriptor = &declaration.source;
    // Stored with `/` separators, which `join` handles on every platform.
    let path: PathBuf = self.root.join(&source.path);
    let content: String = xrf_fs::read_to_string(&path).map_err(|error| {
      XrfError::io(
        format!("Failed to read extern source '{}': {error}", format_path(&path)),
        error.kind(),
      )
    })?;

    Ok(ExternSourceContent {
      name: declaration.name.clone(),
      path: source.path.clone(),
      line: source.line,
      end_line: source.end_line,
      content: Self::take_lines(&content, source.line, source.end_line),
    })
  }

  /// Returns an inclusive, one-based line range, or what is left of it when the file has shrunk since it was parsed.
  fn take_lines(content: &str, line: usize, end_line: usize) -> String {
    let start: usize = line.saturating_sub(1);

    content
      .lines()
      .skip(start)
      .take(end_line.saturating_sub(start))
      .collect::<Vec<&str>>()
      .join("\n")
  }
}
