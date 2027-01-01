use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_cli_core::host_walk::HostWalk;
use xrf_definition::{
  DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{format_path, read_file};
use xrf_ltx_schema::{LtxSchemaIssue, LtxSchemaReader, LtxSchemaReading};

/// Check of a directory of definition files against the schemas of another.
#[derive(Debug)]
pub(crate) struct DefinitionVerification {
  pub(crate) files: usize,
  pub(crate) definitions: usize,
  /// Issues of the schema files.
  pub(crate) schema_issues: Vec<LtxSchemaIssue>,
  /// Issues of the definition files, by file and line.
  pub(crate) issues: DefinitionIssues,
  /// Whether every file parsed. When one did not, what seems missing may be in it, so no reference is checked.
  pub(crate) is_complete: bool,
  pub(crate) duration: Duration,
}

impl DefinitionVerification {
  /// Checks every definition file under `directory` together, against the schema files under `schemas`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read, or when either directory has nothing to check or to check with.
  pub(crate) fn run(directory: &Path, schemas: &Path) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let LtxSchemaReading {
      schemas,
      issues: schema_issues,
    } = Self::read_schemas(schemas)?;
    let layer: DefinitionLayer = Self::read_definitions(directory)?;
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let files: usize = layer.files.len();
    let mut tree: DefinitionTree = DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

    DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);
    issues.sort();

    Ok(Self {
      is_complete: tree.is_complete() && schemas.is_complete(),
      files,
      definitions: tree.list_kinds().map(|kind| tree.list_kind(kind).count()).sum(),
      schema_issues,
      issues,
      duration: started.elapsed(),
    })
  }

  fn read_schemas(directory: &Path) -> XrfResult<LtxSchemaReading> {
    let mut reader: LtxSchemaReader = LtxSchemaReader::default();

    for file in Self::list_files(directory)? {
      let path: String = format_path(&file).to_string();

      if !path.to_ascii_lowercase().ends_with(LtxSchemaReader::FILE_SUFFIX) {
        continue;
      }

      match String::from_utf8(read_file(&file, "Schema file was not read")?) {
        Ok(text) => reader.add_text(&path, &text),
        Err(error) => reader.add_unreadable(&path, format!("is no UTF-8 text: {error}")),
      }
    }

    let reading: LtxSchemaReading = reader.read();

    if reading.issues.is_empty() && reading.schemas.list_kinds().next().is_none() {
      return Err(XrfError::invalid(format!(
        "{} holds no '*{}' file with a schema of a kind of definition",
        format_path(directory),
        LtxSchemaReader::FILE_SUFFIX
      )));
    }

    Ok(reading)
  }

  fn read_definitions(directory: &Path) -> XrfResult<DefinitionLayer> {
    let files: Vec<DefinitionSource> = Self::list_files(directory)?
      .into_iter()
      .map(|file| {
        Ok(DefinitionSource {
          path: format_path(&file).to_string(),
          bytes: read_file(&file, "Definition file was not read")?,
        })
      })
      .collect::<XrfResult<_>>()?;

    if files.is_empty() {
      return Err(XrfError::invalid(format!(
        "{} holds no definition file",
        format_path(directory)
      )));
    }

    Ok(DefinitionLayer { files })
  }

  fn list_files(directory: &Path) -> XrfResult<Vec<PathBuf>> {
    if !directory.is_dir() {
      return Err(XrfError::invalid(format!("{} is no directory", format_path(directory))));
    }

    HostWalk::files_with(directory, XrayExtension::Ltx)
      .into_iter()
      .collect()
  }
}
