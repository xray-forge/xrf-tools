use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::{BTreeMap, HashSet};
use xrf_definition::DefinitionSource;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_job::parallel::prelude::*;
use xrf_sound_definition::{SoundDefinitions, SoundPaths, SoundSettings};
use xrf_sound_xray_import::{ExistingSoundFiles, ImportedSound, ImportedSoundDefinitions, ImportedSoundFile};

use crate::import_xray::sound_import_finding::SoundImportFinding;
use crate::import_xray::sound_import_report::SoundImportReport;
use crate::import_xray::source_sound::SourceSound;
use crate::import_xray::source_sounds::SourceSounds;

/// Imports the sounds of one X-Ray tree into a tree of ours, with rules for their settings.
pub(crate) struct SoundTreeImport<'a> {
  pub(crate) destination: &'a Path,
  /// Whether sounds already at the destination are replaced, and every definition file with rules for sounds there.
  pub(crate) is_forced: bool,
  /// Whether only the rules are written, for sounds that stay where they are.
  pub(crate) is_definitions_only: bool,
}

impl SoundTreeImport<'_> {
  /// Writes the rules for every sound of `input`, a game data tree or its `sounds` directory, and copies the sounds
  /// unless only the rules are asked for. A sound that does not read becomes a finding, and has no copy and no rule
  /// made for it. Nothing is written when none reads.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file replaced, when there are no sounds, the rules do not give each sound its settings,
  /// a copy cannot be written, a file is in the way of an import that is not forced, or one that stays does not read
  /// beside the rules. An error while the copies are put in place or old rules are removed leaves the files done before
  /// it.
  pub(crate) fn import(&self, input: &Path) -> XrfResult<SoundImportReport> {
    let SourceSounds { sounds, findings } = SourceSounds::find(input)?;

    if sounds.is_empty() && findings.is_empty() {
      return Err(XrfError::not_found(format!(
        "No .ogg or .wav sounds in {}",
        format_path(input)
      )));
    }

    let places: Vec<String> = sounds.iter().map(SourceSound::format_place).collect();
    let copies: &[String] = if self.is_definitions_only { &[] } else { &places };
    let existing: ExistingSoundFiles = self.read_existing()?;

    WrittenFiles::new(self.destination)
      .with_files(existing.list_replaced().chain(copies.iter().map(String::as_str)))
      .ensure_free(self.is_forced)?;

    let batch: StagedBatch = StagedBatch::default();
    let outcomes: Vec<Result<ImportedSound, SoundImportFinding>> = sounds
      .par_iter()
      .zip(&places)
      .map(|(sound, place)| self.import_sound(sound, place, &batch))
      .collect::<XrfResult<_>>()?;
    let mut settings: BTreeMap<String, SoundSettings> = BTreeMap::new();
    let mut imported_places: HashSet<String> = HashSet::default();
    let mut report: SoundImportReport = SoundImportReport {
      checked: sounds.len(),
      findings,
      ..SoundImportReport::default()
    };

    for ((sound, place), outcome) in sounds.into_iter().zip(places).zip(outcomes) {
      match outcome {
        Ok(imported) => {
          imported_places.insert(place);
          settings.insert(sound.name.clone(), imported.settings);
          report.push(sound.name, imported);
        }
        Err(finding) => report.findings.push(finding),
      }
    }

    if settings.is_empty() {
      return Ok(report);
    }

    let definitions: ImportedSoundDefinitions = ImportedSoundDefinitions::create(&settings)?;

    let mut written: Vec<DefinitionSource> = Vec::new();

    for (path, ImportedSoundFile { text, presets, rules }) in definitions.files {
      let place: String = Self::format_place(&path);

      batch.stage_creating_directories(&self.destination.join(&place), text.as_bytes())?;
      report.definitions.push(place.clone());
      report.presets += presets;
      report.rules += rules;
      written.push(DefinitionSource {
        path: place,
        bytes: text.into_bytes(),
      });
    }

    // A file of sounds alone may be where the rules go.
    WrittenFiles::new(self.destination)
      .with_files(report.definitions.iter().map(String::as_str))
      .ensure_free(self.is_forced)?;
    existing.check_beside(&written)?;

    batch.publish()?;
    report.removed = self.remove_stale(existing.list_replaced(), &report.definitions)?;
    report.leftovers = self.find_leftovers(&imported_places)?;

    Ok(report)
  }

  /// Reads the settings of one sound, and copies it to its `place` in the batch unless only the rules are written. A
  /// sound that does not read is a finding.
  ///
  /// # Errors
  ///
  /// Returns an error when the copy cannot be written.
  fn import_sound(
    &self,
    sound: &SourceSound,
    place: &str,
    batch: &StagedBatch,
  ) -> XrfResult<Result<ImportedSound, SoundImportFinding>> {
    let imported: XrfResult<(Vec<u8>, ImportedSound)> = xrf_fs::read_file(&sound.file, "Sound was not read")
      .and_then(|bytes| sound.import(&bytes).map(|imported| (bytes, imported)));

    match imported {
      Ok((bytes, imported)) => {
        if !self.is_definitions_only {
          batch.stage_creating_directories(&self.destination.join(place), &bytes)?;
        }

        Ok(Ok(imported))
      }
      Err(error) => Ok(Err(SoundImportFinding::new(&sound.file, error.to_string()))),
    }
  }

  /// Reads the definition files for sounds at the destination, by their places.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be listed or a file cannot be read.
  fn read_existing(&self) -> XrfResult<ExistingSoundFiles> {
    self
      .list_files(&Self::format_place(SoundDefinitions::DIRECTORY), &[XrayExtension::Ltx])?
      .into_iter()
      .map(|path| {
        Ok(DefinitionSource {
          bytes: xrf_fs::read_file(&self.destination.join(&path), "Definitions of sounds were not read")?,
          path,
        })
      })
      .collect::<XrfResult<_>>()
      .map(ExistingSoundFiles::new)
  }

  /// Lists the files with one of `extensions` below `directory` of the destination, by their places. A missing
  /// directory has none.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed.
  fn list_files(&self, directory: &str, extensions: &[XrayExtension]) -> XrfResult<Vec<String>> {
    let directory: PathBuf = self.destination.join(directory);

    if !directory.exists() {
      return Ok(Vec::new());
    }

    HostWalk::files_matching(&directory, |file| extensions.iter().any(|it| it.matches_path(file)))
      .into_iter()
      .map(|file| file.map(|it| self.format_below(&it)))
      .collect()
  }

  /// Finds the sounds at the destination that are not among the `imported` ones, by their places. The new rules are not
  /// made for them.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed.
  fn find_leftovers(&self, imported: &HashSet<String>) -> XrfResult<Vec<String>> {
    let mut files: Vec<String> = self.list_files(SoundPaths::DIRECTORY, &SoundPaths::FORMATS)?;

    // A sound's name is in lower case as the game folds it, by ASCII alone.
    files.retain(|it| !imported.contains(&it.to_ascii_lowercase()));

    Ok(files)
  }

  /// Removes the files at `places` that are not among `written`, and returns the places of those removed.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed or a file cannot be removed.
  fn remove_stale<'a>(&self, places: impl Iterator<Item = &'a str>, written: &[String]) -> XrfResult<Vec<String>> {
    let written: Vec<PathBuf> = written.iter().map(|it| self.destination.join(it)).collect();

    Ok(
      WrittenFiles::new(self.destination)
        .with_files(places)
        .remove_stale(&written)?
        .iter()
        .map(|it| self.format_below(it))
        .collect(),
    )
  }

  /// Returns the place of `file`, its path below the destination.
  fn format_below(&self, file: &Path) -> String {
    xrf_fs::format_portable_path(file.strip_prefix(self.destination).unwrap_or(file))
  }

  /// Returns the place of a definition file, or of their directory, from its path in a tree.
  fn format_place(path: &str) -> String {
    path.replace('\\', "/")
  }
}
