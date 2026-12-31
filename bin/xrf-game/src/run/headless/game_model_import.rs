use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_game_server::GameFileSystem;
use xrf_gltf::GltfFormat;
use xrf_model_xray_import::{ModelImportReport, ModelSourceFile, ModelTreeImport, StagedModelImport};

use crate::launch::game_model_import_mode::GameModelImportMode;

/// Import of a tree's X-Ray models and motion banks beside its definitions, as part of `import-xray-definitions`.
pub(crate) struct GameModelImport {
  /// Root of the tree written to, which holds `definitions` and `models`.
  root: PathBuf,
}

impl GameModelImport {
  /// Name of the directory that the game reads definitions from. Those of models are in `models` below it.
  const DEFINITIONS: &'static str = "definitions";

  /// Creates the import into the tree whose definitions are in `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when `directory` has another name, since the game would not find the models from it.
  pub(crate) fn new(directory: &Path) -> XrfResult<Self> {
    let directory: PathBuf = std::path::absolute(directory)?;

    directory
      .parent()
      .filter(|_| directory.file_name() == Some(OsStr::new(Self::DEFINITIONS)))
      .map(|root| Self {
        root: root.to_path_buf(),
      })
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "'--models' writes to 'models' beside the directory of the definitions, which must be named '{}': {}",
          Self::DEFINITIONS,
          format_path(&directory)
        ))
      })
  }

  /// Creates the import that `mode` asks for, into the tree whose definitions are in `directory`; `None` when no
  /// models are to be written. Adds to `notes` why, when that was not asked for.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::new`] does when models are asked for, or when those already there cannot be listed.
  pub(crate) fn choose(
    mode: GameModelImportMode,
    directory: &Path,
    notes: &mut Vec<String>,
  ) -> XrfResult<Option<Self>> {
    match mode {
      GameModelImportMode::Always => Self::new(directory).map(Some),
      GameModelImportMode::Never => Ok(None),
      GameModelImportMode::Auto => {
        let Ok(import) = Self::new(directory) else {
          notes.push(format!(
            "Wrote no models, as the game reads them only beside a directory of definitions named '{}'",
            Self::DEFINITIONS
          ));

          return Ok(None);
        };

        if ModelTreeImport::has_models(&import.root)? {
          notes.push(format!(
            "Left the models in {} as they were: '--force --models' replaces them",
            format_path(&import.root)
          ));

          return Ok(None);
        }

        Ok(Some(import))
      }
    }
  }

  /// Converts every model and motion bank of `files`, to be put in place by [`StagedModelImport::publish`]. Their
  /// textures stay where the game finds them.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched, a file cannot be written, or one exists without `is_forced`.
  pub(crate) fn stage(&self, files: &GameFileSystem, is_forced: bool) -> XrfResult<StagedModelImport> {
    let import: ModelTreeImport<'_> = ModelTreeImport {
      destination: &self.root,
      search: files.search()?,
      format: GltfFormat::Binary,
      is_forced,
      is_copying_textures: false,
    };

    import.stage(ModelSourceFile::list_all(&import.search)?)
  }

  /// Writes to `output` a note for each model that was left out or changed, then what was written.
  pub(crate) fn write_report(&self, report: &ModelImportReport, output: &mut impl Write) -> io::Result<()> {
    for finding in &report.findings {
      writeln!(output, "Note, not imported: {finding}")?;
    }

    for warning in report.list_warnings() {
      writeln!(output, "Note, {warning}")?;
    }

    for result in report.list_results(&self.root) {
      writeln!(output, "{result}")?;
    }

    Ok(())
  }
}
