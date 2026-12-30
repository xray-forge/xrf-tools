use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::{BTreeMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_job::parallel::prelude::*;
use xrf_ltx::Ltx;
use xrf_model_xray_import::{ImportedModel, SharedRigs, XrayModelImport};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayMountMode, XrayRootProbe, XraySearch, XraySearchPlan};

use crate::import_xray::bank_tree_import::BankTreeImport;
use crate::import_xray::model_import_finding::ModelImportFinding;
use crate::import_xray::model_import_report::ModelImportReport;
use crate::import_xray::source_model::SourceModel;

/// Imports the X-Ray models and motion banks of one game data tree into a directory laid out as a tree of its own.
pub(crate) struct ModelTreeImport<'a> {
  pub(crate) destination: &'a Path,
  /// Roots searched for textures, motion banks and skeletons after the models' own tree.
  pub(crate) roots: &'a [PathBuf],
  /// Whether files already at the destination are replaced.
  pub(crate) is_forced: bool,
}

impl ModelTreeImport<'_> {
  /// Imports the model or the motion bank at `source`, or every one below it.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file written, when there is none, two models have one place, they are of several trees,
  /// a root cannot be searched, a file cannot be written, or one is in the way of an import that is not forced.
  /// Textures in the way are known once the models are converted, so directories may be left empty then.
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

    // A source that is a file was found above, whatever its extension is, and so was a directory that does not read.
    if source.is_dir() {
      files.extend(
        HostWalk::files_with(source, XrayExtension::Omf)
          .into_iter()
          .filter_map(Result::ok),
      );
    }

    let Some(first) = files.first() else {
      return Err(XrfError::not_found(format!(
        "No OGF models or OMF motion banks under {}",
        format_path(source)
      )));
    };

    // Absolute, since the tree may be above what a relative path shows.
    let tree: Option<PathBuf> = XrayRootProbe::implied_root(std::path::absolute(first)?);

    report.checked_banks = files.iter().filter(|it| XrayExtension::Omf.matches_path(it)).count();
    report.checked = files.len() - report.checked_banks;

    let sources: Vec<SourceModel> = Self::place_models(files, source, tree.as_deref(), &mut report.findings)?;
    let places: Vec<String> = sources
      .iter()
      .flat_map(|it| &it.written)
      .map(SourceModel::format_place)
      .collect();
    let (banks, models): (Vec<SourceModel>, Vec<SourceModel>) = sources.into_iter().partition(SourceModel::is_bank);
    let banks: BankTreeImport<'_> = BankTreeImport {
      destination: self.destination,
      banks: &banks,
      places: &places,
    };

    let user_data: Vec<String> = models
      .iter()
      .filter_map(|it| it.user_data.as_ref())
      .map(SourceModel::format_place)
      .collect();

    // Which models have user data is known once they are read, and a file of one that has none any more is stale.
    WrittenFiles::new(self.destination)
      .with_files(places.iter().chain(&user_data).map(String::as_str))
      .ensure_free(self.is_forced)?;
    banks.ensure_none_stale(self.is_forced)?;

    let standing_rigs: HashSet<String> = self.find_standing_rigs(&models)?;

    let search: XraySearch = self.open_search(tree.as_deref())?;
    let batch: StagedBatch = StagedBatch::default();
    let importer: XrayModelImport<'_> = XrayModelImport::new(&search);
    let outcomes: Vec<Result<ImportedModel, ModelImportFinding>> = models
      .par_iter()
      .map(|model| self.import_model(&importer, &batch, model))
      .collect::<XrfResult<_>>()?;
    let mut textures: BTreeMap<String, XrayAsset> = BTreeMap::new();
    let mut rigs: SharedRigs = SharedRigs::keeping(standing_rigs);
    // Places of user data that a model imported now does not have.
    let mut stale: Vec<&XrayLogicalPath> = Vec::new();

    for (source, outcome) in models.iter().zip(outcomes) {
      match outcome {
        Ok(model) => {
          self.stage_definitions(&batch, &model, &mut rigs, &mut report)?;

          match (&source.user_data, &model.user_data) {
            (Some(place), Some(text)) => {
              self.stage_text(&batch, place, text)?;
              report.user_data += 1;
            }
            (Some(place), None) => stale.push(place),
            (None, _) => {}
          }

          report.imported += 1;
          report.vertices += model.vertices;
          report.triangles += model.triangles;
          report.shapes += model.shapes;
          report.clips += model.clip_set.map_or(0, |it| it.clips.len());
          report.missing_textures.extend(model.missing_textures);
          report.missing_banks.extend(model.missing_banks);

          if !model.skipped_shapes.is_empty() {
            report
              .skipped_shapes
              .insert(SourceModel::format_place(&model.path), model.skipped_shapes);
          }

          if !model.skipped_joints.is_empty() {
            report
              .skipped_joints
              .insert(SourceModel::format_place(&model.path), model.skipped_joints);
          }

          if !model.skipped_translations.is_empty() {
            report
              .skipped_translations
              .insert(SourceModel::format_place(&model.path), model.skipped_translations);
          }

          if model.repaired_vertices > 0 {
            report
              .repaired
              .insert(SourceModel::format_place(&model.path), model.repaired_vertices);
          }

          textures.extend(
            model
              .textures
              .into_iter()
              .map(|it| (SourceModel::format_place(it.get_logical_path()), it)),
          );
        }
        Err(finding) => report.findings.push(finding),
      }
    }

    report.textures = textures.len();

    let imported: Vec<&SourceModel> = banks.import(&search, &batch, &mut report)?;

    self.stage_textures(&search, &batch, &textures)?;
    batch.publish()?;
    report.removed = banks.remove_stale(&imported)?;
    report.removed.extend(self.remove_user_data(&stale)?);

    Ok(report)
  }

  /// Finds each source's place in `tree`, or below `meshes` as it is below `source` when it sits in none. One whose
  /// name cannot be a place becomes a finding, and so does a motion bank that does not read or has the place of an
  /// earlier file, and any whose definitions would have the name of another's.
  ///
  /// # Errors
  ///
  /// Returns an error when a source is outside `tree`, or two models have one place.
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
    let mut places: Vec<(PathBuf, String)> = Vec::with_capacity(files.len());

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

      places.push((
        file,
        match tree {
          Some(_) => place,
          None => format!("meshes/{place}"),
        },
      ));
    }

    let opened: Vec<Result<SourceModel, ModelImportFinding>> = places
      .into_par_iter()
      .map(|(file, place)| {
        SourceModel::open(file.clone(), &place).map_err(|error| ModelImportFinding::new(&file, error.to_string()))
      })
      .collect();
    let mut sources: Vec<SourceModel> = Vec::with_capacity(opened.len());
    // Files by the places they are written to.
    let mut taken: BTreeMap<String, PathBuf> = BTreeMap::new();
    // And by the names of their definitions.
    let mut named: BTreeMap<String, PathBuf> = BTreeMap::new();

    for source in opened {
      let source: SourceModel = match source {
        Ok(source) => source,
        Err(finding) => {
          findings.push(finding);

          continue;
        }
      };
      let written: Vec<String> = source.written.iter().map(SourceModel::format_place).collect();

      if let Some((place, earlier)) = written.iter().find_map(|it| taken.get_key_value(it)) {
        let error: String = format!(
          "{} and {} would both be written as {place}",
          format_path(earlier),
          format_path(&source.file)
        );

        if source.is_bank() {
          findings.push(ModelImportFinding::new(&source.file, error));

          continue;
        }

        return Err(XrfError::invalid(error));
      }

      if let Some((name, earlier)) = source.names.iter().find_map(|it| named.get_key_value(it)) {
        findings.push(ModelImportFinding::new(
          &source.file,
          format!(
            "Its definitions would have the name {name}, as those of {} do: rename one of the two",
            format_path(earlier)
          ),
        ));

        continue;
      }

      taken.extend(written.into_iter().map(|it| (it, source.file.clone())));
      named.extend(source.names.iter().map(|it| (it.clone(), source.file.clone())));
      sources.push(source);
    }

    Ok(sources)
  }

  /// Opens the search for textures and skeletons: the sources' own tree, then each further root.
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

  /// Finds the names of `models` whose definitions at the destination hold a rig, which others there may use.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read, or is a partition file of X-Ray, which the engine reads and an import
  /// into its own tree would replace.
  fn find_standing_rigs(&self, models: &[SourceModel]) -> XrfResult<HashSet<String>> {
    let places: Vec<String> = models
      .iter()
      .map(|it| XrayModelImport::name_definitions(&it.whole).map(|it| SourceModel::format_place(&it)))
      .collect::<XrfResult<_>>()?;
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(places.iter().map(String::as_str))
      .find_each()?;
    let mut rigs: HashSet<String> = HashSet::default();

    for (name, file) in models.iter().flat_map(|it| &it.names).zip(standing) {
      let Some(file) = file else {
        continue;
      };
      let content: Vec<u8> = xrf_fs::read_file(&file, "Definitions were not read")?;
      // One that does not parse holds nothing for others to use.
      let Ok(config) = Ltx::read_from_str(&String::from_utf8_lossy(&content)) else {
        continue;
      };

      if XrayModelImport::is_partition_file(&config) {
        return Err(XrfError::invalid(format!(
          "{} lists the partitions of X-Ray's model and is not replaced: import into another directory",
          format_path(&file)
        )));
      }

      if config.has_section(&format!("rig.{name}.bones")) {
        rigs.insert(name.clone());
      }
    }

    Ok(rigs)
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

  /// Stages the definitions of a model, with its rig unless an earlier one has it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  fn stage_definitions(
    &self,
    batch: &StagedBatch,
    model: &ImportedModel,
    rigs: &mut SharedRigs,
    report: &mut ModelImportReport,
  ) -> XrfResult {
    let rig: String = rigs.name_rig(model);

    if rig == model.name {
      report.rigs += 1;
    }

    self.stage_text(
      batch,
      &XrayModelImport::name_definitions(&model.path)?,
      &model.format_definitions(&rig),
    )
  }

  fn stage_text(&self, batch: &StagedBatch, place: &XrayLogicalPath, text: &str) -> XrfResult {
    batch.stage_creating_directories(&self.destination.join(place.to_host_relative_path()), text.as_bytes())?;

    Ok(())
  }

  /// Removes the files at `places` that an earlier import wrote, and returns where they were.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed or a file cannot be removed.
  fn remove_user_data(&self, places: &[&XrayLogicalPath]) -> XrfResult<Vec<String>> {
    let places: Vec<String> = places.iter().map(|it| SourceModel::format_place(it)).collect();
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(places.iter().map(String::as_str))
      .find_each()?;
    let mut removed: Vec<String> = Vec::new();

    for (place, file) in places.into_iter().zip(standing) {
      if let Some(file) = file {
        xrf_fs::remove_file(&file)?;
        removed.push(place);
      }
    }

    Ok(removed)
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
}
