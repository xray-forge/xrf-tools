use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_fs::{WrittenFiles, format_path};
use xrf_gltf::GltfFormat;
use xrf_job::parallel::prelude::*;
use xrf_model_xray_import::{ImportedClips, XrayModelImport, XrayMotionImport};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::import_xray::model_import_finding::ModelImportFinding;
use crate::import_xray::model_import_report::ModelImportReport;
use crate::import_xray::model_staging::ModelStaging;
use crate::import_xray::source_model::SourceModel;

/// Imports the motion banks of a tree beside its models.
pub(crate) struct BankTreeImport<'a> {
  pub(crate) destination: &'a Path,
  pub(crate) banks: &'a [SourceModel],
  /// Places of everything the run writes but textures.
  pub(crate) places: &'a [String],
  pub(crate) format: GltfFormat,
}

impl<'a> BankTreeImport<'a> {
  /// Refuses an unforced run when files of an earlier import would be left stale beside the new ones.
  ///
  /// # Errors
  ///
  /// Returns an error naming the files, or one of a directory that cannot be listed.
  pub(crate) fn ensure_none_stale(&self, is_forced: bool) -> XrfResult {
    if is_forced {
      return Ok(());
    }

    let mut stale: Vec<String> = Vec::new();

    for bank in self.banks {
      stale.extend(self.find_stale(bank)?.iter().map(|it| self.format_below(it)));
    }

    if stale.is_empty() {
      Ok(())
    } else {
      Err(WrittenFiles::new_replace_refusal(
        &format_path(self.destination).to_string(),
        &stale,
      ))
    }
  }

  /// Converts the banks and stages their clips. Returns the banks that were converted.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written.
  pub(crate) fn import(
    &self,
    search: &XraySearch,
    staging: &ModelStaging<'_>,
    report: &mut ModelImportReport,
  ) -> XrfResult<Vec<&'a SourceModel>> {
    // Finding skeletons reads every model of the search.
    if self.banks.is_empty() {
      return Ok(Vec::new());
    }

    let importer: XrayMotionImport = XrayMotionImport::new(search, self.format);
    let outcomes: Vec<Result<Vec<ImportedClips>, ModelImportFinding>> = self
      .banks
      .par_iter()
      .map(|bank| Self::import_bank(&importer, staging, bank))
      .collect::<XrfResult<_>>()?;
    let mut imported: Vec<&SourceModel> = Vec::new();

    for (bank, outcome) in self.banks.iter().zip(outcomes) {
      match outcome {
        Ok(files) => {
          imported.push(bank);

          for file in files {
            report.clips += file.clip_set.clips.len();
            report.clip_files += 1;

            if !file.skipped_translations.is_empty() {
              report
                .skipped_translations
                .insert(SourceModel::format_place(&file.path), file.skipped_translations);
            }
          }
        }
        Err(finding) => report.findings.push(finding),
      }
    }

    report.imported_banks = imported.len();

    Ok(imported)
  }

  /// Removes the files an earlier import wrote for `banks` that this one did not write again, and returns their places.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed or a file cannot be removed.
  pub(crate) fn remove_stale(&self, banks: &[&SourceModel]) -> XrfResult<Vec<String>> {
    let mut removed: Vec<String> = Vec::new();

    for bank in banks {
      for file in self.find_stale(bank)? {
        xrf_fs::remove_file(&file)?;
        removed.push(self.format_below(&file));
      }
    }

    Ok(removed)
  }

  /// Finds the files an earlier import wrote for `bank` at places this run does not write: a bank that shrank is one
  /// file and no more a directory of them, or in the other form of glTF. A file that was edited since, or is of another
  /// source, is not among them. The definitions and the arrays of a stale file are stale too.
  fn find_stale(&self, bank: &SourceModel) -> XrfResult<Vec<PathBuf>> {
    let whole: PathBuf = PathBuf::from(SourceModel::format_place(&bank.whole));
    let forms: [String; 2] =
      GltfFormat::ALL.map(|it| whole.with_extension(it.get_extension()).to_string_lossy().into_owned());
    let found: Vec<PathBuf> = WrittenFiles::new(self.destination)
      .with_family(&format!("{}/", whole.with_extension("").to_string_lossy()))
      .with_files(forms.iter().map(String::as_str))
      .find_existing()?;
    let is_written = |file: &Path| self.places.contains(&self.format_below(file).to_lowercase());
    let mut stale: Vec<PathBuf> = Vec::new();

    for file in found {
      if !is_written(&file)
        && GltfFormat::find_by_path(&file).is_some()
        && file.is_file()
        && XrayMotionImport::is_written_from(&xrf_fs::read(&file)?, &bank.path)
      {
        let place: XrayLogicalPath = XrayLogicalPath::new(&self.format_below(&file))?;
        let definitions: PathBuf = self
          .destination
          .join(XrayModelImport::name_definitions(&place)?.to_host_relative_path());
        let buffer: PathBuf = file.with_extension(GltfFormat::BUFFER_EXTENSION);

        stale.push(file);
        stale.extend(
          [definitions, buffer]
            .into_iter()
            .filter(|it| it.is_file() && !is_written(it)),
        );
      }
    }

    Ok(stale)
  }

  /// Converts one motion bank and stages its clips, or tells why it cannot be converted.
  ///
  /// # Errors
  ///
  /// Returns an error when the clips cannot be written.
  fn import_bank(
    importer: &XrayMotionImport,
    staging: &ModelStaging<'_>,
    bank: &SourceModel,
  ) -> XrfResult<Result<Vec<ImportedClips>, ModelImportFinding>> {
    let converted: XrfResult<Vec<ImportedClips>> =
      xrf_fs::read_file(&bank.file, "Motion bank was not read").and_then(|omf| importer.import(omf, &bank.path));

    match converted {
      Ok(mut files) => {
        for file in &mut files {
          // Taken out, so that a run over a whole tree does not hold every bank at once.
          staging.stage_content(&file.path, &std::mem::take(&mut file.content))?;
          staging.stage(
            &XrayModelImport::name_definitions(&file.path)?,
            file.format_definitions().as_bytes(),
          )?;
        }

        Ok(Ok(files))
      }
      Err(error) => Ok(Err(ModelImportFinding::new(&bank.file, error.to_string()))),
    }
  }

  /// Writes the place of a file at the destination as reports name it.
  fn format_below(&self, file: &Path) -> String {
    xrf_fs::format_portable_path(file.strip_prefix(self.destination).unwrap_or(file))
  }
}
