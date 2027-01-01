use std::path::{Path, PathBuf};

use xrf_definition::DefinitionSource;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::{DirEntry, StagedBatch, WrittenFiles};
use xrf_game_graph::LevelGraph;
use xrf_sound_xray_import::ExistingSoundFiles;

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::xray_definition_import::XrayDefinitionImport;
use crate::level::level_import::LevelImport;
use crate::placement::placement_import::PlacementImport;
use crate::sound::sound_import::SoundImport;

/// Directory that an import is written to, a tree's `definitions`.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionImportDirectory<'a> {
  path: &'a Path,
}

impl<'a> DefinitionImportDirectory<'a> {
  /// Creates the directory at `path`, which need not exist.
  pub fn new(path: &'a Path) -> Self {
    Self { path }
  }

  /// Checks that nothing here stands in the way of [`Self::write`].
  ///
  /// # Errors
  ///
  /// Returns an already-exists error when a file to replace exists and `is_forced` is not set, or an invalid error when
  /// a file for sounds that stays does not read beside the new ones.
  pub fn check(&self, import: &XrayDefinitionImport, is_forced: bool) -> XrfResult {
    self.find_old_sounds(import, is_forced).map(|_| ())
  }

  /// Writes every file of `import`, and returns the paths of the old files with settings of sounds that it removed.
  ///
  /// # Errors
  ///
  /// Returns an error of [`Self::check`] or of a file that cannot be written, with nothing changed, or an IO error when
  /// a written file cannot be put in place or an old one removed.
  pub fn write(&self, import: &XrayDefinitionImport, is_forced: bool) -> XrfResult<Vec<String>> {
    let old_sounds: WrittenFiles = self.find_old_sounds(import, is_forced)?;
    let staged: StagedBatch = StagedBatch::default();

    for file in &import.files {
      staged.stage_creating_directories(&self.path.join(&file.path), file.text.as_bytes())?;
    }

    for graph in &import.graphs {
      staged.stage_creating_directories(&self.path.join(&graph.path), &graph.bytes)?;
    }

    staged.publish()?;

    let written: Vec<PathBuf> = import.files.iter().map(|file| self.path.join(&file.path)).collect();

    Ok(
      old_sounds
        .remove_stale(&written)?
        .iter()
        .map(|path| xrf_fs::format_portable_path(path.strip_prefix(self.path).unwrap_or(path)))
        .collect(),
    )
  }

  /// Lists the files of levels, placements and sounds that `import` does not write, such as those of another spawn's
  /// levels or written by hand. The game reads those of the levels it has, and all of those for sounds.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory of them does not read.
  pub fn list_other_files(&self, import: &XrayDefinitionImport) -> XrfResult<Vec<String>> {
    let mut others: Vec<String> = self.list_files(&[
      LevelImport::DIRECTORY,
      PlacementImport::DIRECTORY,
      SoundImport::DIRECTORY,
    ])?;

    others.retain(|path| !import.list_paths().any(|written| written.eq_ignore_ascii_case(path)));

    Ok(others)
  }

  /// Finds the files with settings of sounds that `import` replaces, once nothing here stands in its way. The game
  /// would read those files beside the new ones, so with sounds in the tree each counts as one to replace.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::check`] does.
  fn find_old_sounds(&self, import: &XrayDefinitionImport, is_forced: bool) -> XrfResult<WrittenFiles> {
    let existing: ExistingSoundFiles = if import.has_sounds {
      self.read_sounds()?
    } else {
      ExistingSoundFiles::default()
    };
    let old_sounds: WrittenFiles = WrittenFiles::new(self.path).with_files(existing.list_replaced());

    old_sounds
      .clone()
      .with_files(import.list_paths())
      .ensure_free(is_forced)?;

    let sounds: Vec<DefinitionSource> = import
      .files
      .iter()
      .filter(|file| SoundImport::has_file(&file.path))
      .map(DefinitionImportFile::to_source)
      .collect();

    existing.check_beside(&sounds)?;

    Ok(old_sounds)
  }

  /// Reads the files for sounds.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory or a file does not read.
  fn read_sounds(&self) -> XrfResult<ExistingSoundFiles> {
    self
      .list_files(&[SoundImport::DIRECTORY])?
      .into_iter()
      .map(|path| {
        Ok(DefinitionSource {
          bytes: xrf_fs::read_file(&self.path.join(&path), "Definitions of sounds were not read")?,
          path,
        })
      })
      .collect::<XrfResult<_>>()
      .map(ExistingSoundFiles::new)
  }

  /// Lists the definition files and level graphs in `directories`, and in those within them, by their paths here with
  /// `/` separators. A missing directory has none.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory does not read.
  fn list_files(&self, directories: &[&str]) -> XrfResult<Vec<String>> {
    let mut found: Vec<String> = Vec::new();
    let mut directories: Vec<String> = directories.iter().copied().map(String::from).collect();

    while let Some(directory) = directories.pop() {
      let files: PathBuf = self.path.join(&directory);

      if !files.is_dir() {
        continue;
      }

      for entry in xrf_fs::read_dir(files)? {
        let entry: DirEntry = entry?;
        let name: PathBuf = PathBuf::from(entry.file_name());
        let path: String = format!("{directory}/{}", name.display());

        if entry.file_type()?.is_dir() {
          directories.push(path);
        } else if Self::is_listed(&name) {
          found.push(path);
        }
      }
    }

    found.sort();

    Ok(found)
  }

  /// Returns whether the file `name` holds definitions or a level's graph.
  fn is_listed(name: &Path) -> bool {
    XrayExtension::Ltx.matches_path(name)
      || name
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(LevelGraph::FILE_EXTENSION))
  }
}
