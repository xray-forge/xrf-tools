use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_job::parallel::prelude::*;
use xrf_model_xray_import::{ImportedModel, XrayModelImport};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayMountMode, XrayRootProbe, XraySearch, XraySearchPlan};

use crate::import_xray::model_import_finding::ModelImportFinding;
use crate::import_xray::model_import_report::ModelImportReport;
use crate::import_xray::source_model::SourceModel;

/// Imports the X-Ray models of one game data tree into a directory laid out as a tree of its own.
pub(crate) struct ModelTreeImport<'a> {
  pub(crate) destination: &'a Path,
  /// Roots searched for textures after the models' own tree.
  pub(crate) roots: &'a [PathBuf],
  /// Whether files already at the destination are replaced.
  pub(crate) is_forced: bool,
}

impl ModelTreeImport<'_> {
  /// Imports the model at `source`, or every model below it.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file written, when there is no model, two of them have one place, they are of several
  /// trees, a root cannot be searched, a file cannot be written, or one is in the way of an import that is not forced.
  /// The textures in the way are known once the models are converted, so directories may be left empty then.
  pub(crate) fn import(&self, source: &Path) -> XrfResult<ModelImportReport> {
    let mut report: ModelImportReport = ModelImportReport::default();
    let mut files: Vec<PathBuf> = Vec::new();

    for file in HostWalk::files_with(source, XrayExtension::Ogf) {
      match file {
        Ok(file) => files.push(file),
        // Nothing else is there to import when the source itself cannot be read.
        Err(error) if !source.exists() => return Err(error),
        Err(error) => report.findings.push(ModelImportFinding::new(source, error.to_string())),
      }
    }

    let Some(first) = files.first() else {
      return Err(XrfError::not_found(format!(
        "No OGF models under {}",
        format_path(source)
      )));
    };

    // Absolute, since the tree may be above what a relative path shows.
    let tree: Option<PathBuf> = XrayRootProbe::implied_root(std::path::absolute(first)?);

    report.checked = files.len();

    let models: Vec<SourceModel> = Self::place_models(files, source, tree.as_deref(), &mut report.findings)?;
    let written: Vec<String> = models.iter().map(|it| Self::format_place(&it.written)).collect();

    WrittenFiles::new(self.destination)
      .with_files(written.iter().map(String::as_str))
      .ensure_free(self.is_forced)?;

    let search: XraySearch = self.open_search(tree.as_deref())?;
    let batch: StagedBatch = StagedBatch::default();
    let importer: XrayModelImport<'_> = XrayModelImport::new(&search);
    let outcomes: Vec<Result<ImportedModel, ModelImportFinding>> = models
      .par_iter()
      .map(|model| self.import_model(&importer, &batch, model))
      .collect::<XrfResult<_>>()?;
    let mut textures: BTreeMap<String, XrayAsset> = BTreeMap::new();

    for outcome in outcomes {
      match outcome {
        Ok(model) => {
          report.imported += 1;
          report.vertices += model.vertices;
          report.triangles += model.triangles;
          report.shapes += model.shapes;
          report.missing_textures.extend(model.missing_textures);

          if !model.skipped_shapes.is_empty() {
            report
              .skipped_shapes
              .insert(Self::format_place(&model.path), model.skipped_shapes);
          }

          if model.repaired_vertices > 0 {
            report
              .repaired
              .insert(Self::format_place(&model.path), model.repaired_vertices);
          }

          textures.extend(
            model
              .textures
              .into_iter()
              .map(|it| (Self::format_place(it.get_logical_path()), it)),
          );
        }
        Err(finding) => report.findings.push(finding),
      }
    }

    report.textures = textures.len();

    self.stage_textures(&search, &batch, &textures)?;
    batch.publish()?;

    Ok(report)
  }

  /// Finds each model's place in `tree`, or below `meshes` as it is below `source` when it sits in none. A model whose
  /// name cannot be a place becomes a finding.
  ///
  /// # Errors
  ///
  /// Returns an error when a model is outside `tree`, or two have one place.
  pub(crate) fn place_models(
    files: Vec<PathBuf>,
    source: &Path,
    tree: Option<&Path>,
    findings: &mut Vec<ModelImportFinding>,
  ) -> XrfResult<Vec<SourceModel>> {
    let source: PathBuf = std::path::absolute(source)?;
    // A source that is a file has its name alone below it.
    let base: &Path = match tree {
      Some(tree) => tree,
      None if source.is_file() => source.parent().unwrap_or(&source),
      None => &source,
    };
    let mut models: BTreeMap<String, SourceModel> = BTreeMap::new();

    for file in files {
      let absolute: PathBuf = std::path::absolute(&file)?;
      let place: &Path = absolute.strip_prefix(base).map_err(|_| {
        XrfError::invalid(format!(
          "{} is not in {}: import one game data tree at a time",
          format_path(&file),
          format_path(base)
        ))
      })?;
      let place: String = xrf_fs::format_portable_path(place);
      let place: String = match tree {
        Some(_) => place,
        None => format!("meshes/{place}"),
      };
      let model: SourceModel = match SourceModel::new(file.clone(), &place) {
        Ok(model) => model,
        Err(error) => {
          findings.push(ModelImportFinding::new(&file, error.to_string()));

          continue;
        }
      };

      if let Some(earlier) = models.insert(Self::format_place(&model.written), model) {
        return Err(XrfError::invalid(format!(
          "{} and {} would both be written as {}",
          format_path(&earlier.file),
          format_path(&file),
          Self::format_place(&earlier.written)
        )));
      }
    }

    Ok(models.into_values().collect())
  }

  /// Opens the search for textures: the models' own tree, then each further root.
  ///
  /// # Errors
  ///
  /// Returns an error when a root is not there or cannot be read as one.
  fn open_search(&self, tree: Option<&Path>) -> XrfResult<XraySearch> {
    let mut plan: XraySearchPlan = XraySearchPlan::new();

    if let Some(tree) = tree {
      plan = plan.with_root_mode("tree", tree, XrayMountMode::Directory)?;
    }

    for root in self.roots {
      if !root.exists() {
        return Err(XrfError::not_found(format!(
          "No root to search at {}",
          format_path(root)
        )));
      }

      plan = plan.with_root(root.display().to_string(), root)?;
    }

    plan.open()
  }

  /// Converts one model and stages it, or tells why it cannot be converted.
  ///
  /// # Errors
  ///
  /// Returns an error when the converted model cannot be written.
  fn import_model(
    &self,
    importer: &XrayModelImport<'_>,
    batch: &StagedBatch,
    source: &SourceModel,
  ) -> XrfResult<Result<ImportedModel, ModelImportFinding>> {
    let converted: XrfResult<ImportedModel> =
      xrf_fs::read_file(&source.file, "Model was not read").and_then(|ogf| importer.import(ogf, &source.path));

    match converted {
      Ok(mut model) => {
        let target: PathBuf = self.destination.join(model.path.to_host_relative_path());

        // Taken out, so that a run over a whole tree does not hold every model at once.
        batch.stage_creating_directories(&target, &std::mem::take(&mut model.bytes))?;

        Ok(Ok(model))
      }
      Err(error) => Ok(Err(ModelImportFinding::new(&source.file, error.to_string()))),
    }
  }

  /// Stages a copy of each texture, by its place, that the destination does not hold yet.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture cannot be copied, or, unless forced, naming those the destination holds otherwise.
  fn stage_textures(
    &self,
    search: &XraySearch,
    batch: &StagedBatch,
    textures: &BTreeMap<String, XrayAsset>,
  ) -> XrfResult {
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(textures.keys().map(String::as_str))
      .find_each()?;
    let copies: Vec<((&String, &XrayAsset), Option<PathBuf>)> = textures.iter().zip(standing).collect();
    let changed: Vec<Option<String>> = copies
      .into_par_iter()
      .map(|((place, texture), standing)| {
        let content: Vec<u8> = search.read_asset(texture)?;

        if let Some(standing) = &standing {
          if xrf_fs::read_file(standing, "Texture was not read")? == content {
            return Ok(None);
          }

          if !self.is_forced {
            return Ok(Some(place.clone()));
          }
        }

        let target: PathBuf = standing.unwrap_or_else(|| {
          self
            .destination
            .join(texture.get_logical_path().to_host_relative_path())
        });

        batch.stage_creating_directories(&target, &content)?;

        Ok(None)
      })
      .collect::<XrfResult<_>>()?;
    let changed: Vec<String> = changed.into_iter().flatten().collect();

    if changed.is_empty() {
      return Ok(());
    }

    Err(WrittenFiles::new_replace_refusal(
      &format_path(self.destination).to_string(),
      &changed,
    ))
  }

  /// Writes a place in a tree as reports name it.
  fn format_place(path: &XrayLogicalPath) -> String {
    path.as_str().replace('\\', "/")
  }
}
