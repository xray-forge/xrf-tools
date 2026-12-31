use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_definition::DefinitionKey;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_gltf::GltfFormat;
use xrf_job::parallel::prelude::*;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, ModelName, ModelSchemas, RigDefinition};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan};

use crate::definition::shared_rigs::SharedRigs;
use crate::definition::shared_sources::SharedSources;
use crate::imported_model::ImportedModel;
use crate::tree::bank_tree_import::BankTreeImport;
use crate::tree::model_import_finding::ModelImportFinding;
use crate::tree::model_import_report::ModelImportReport;
use crate::tree::model_source_file::ModelSourceFile;
use crate::tree::model_staging::ModelStaging;
use crate::tree::source_model::SourceModel;
use crate::tree::staged_model_import::StagedModelImport;
use crate::tree::standing_definitions::StandingDefinitions;
use crate::xray_model_import::XrayModelImport;

/// Import of the X-Ray models and motion banks of one game data tree into a directory laid out as a tree of its own.
pub struct ModelTreeImport<'a> {
  /// Root of the tree written to: a model goes under `models`, its definitions under `definitions\models`.
  pub destination: &'a Path,
  /// Where textures, motion banks and skeletons are looked for.
  pub search: XraySearch,
  /// Form of the written models and clips.
  pub format: GltfFormat,
  /// Whether files already at the destination are replaced.
  pub is_forced: bool,
  /// Whether the textures that the models name are copied to the destination. A tree that has them needs no copy.
  pub is_copying_textures: bool,
}

impl ModelTreeImport<'_> {
  /// Returns whether the tree at `destination` has a model or a definition of one, imported or not.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn has_models(destination: &Path) -> XrfResult<bool> {
    for directory in [ModelName::DIRECTORY, ModelSchemas::DIRECTORY] {
      let directory: PathBuf = destination.join(directory.replace('\\', "/"));

      if !directory.is_dir() {
        continue;
      }

      let files: Vec<XrayAsset> = XraySearchPlan::new()
        .with_root_mode("destination", &directory, XrayMountMode::Directory)?
        .open()?
        .list_files();

      if files
        .iter()
        .map(XrayAsset::get_logical_path)
        .any(|it| it.has_extension(XrayExtension::Ltx) || GltfFormat::find_by_path(Path::new(it.as_str())).is_some())
      {
        return Ok(true);
      }
    }

    Ok(false)
  }

  /// Converts the models and motion banks `files`, and stages what they become beside its places at the destination.
  /// [`StagedModelImport::publish`] puts it there; dropped, it changes no file, but may leave directories empty.
  ///
  /// # Errors
  ///
  /// Returns an error when two models have one place, a file cannot be written, or one is in the way of an import that
  /// is not forced.
  pub fn stage(&self, mut files: Vec<ModelSourceFile>) -> XrfResult<StagedModelImport> {
    files.sort_by_cached_key(ModelSourceFile::get_order);

    let mut report: ModelImportReport = ModelImportReport::default();

    report.checked_banks = files.iter().filter(|it| it.is_bank()).count();
    report.checked = files.len() - report.checked_banks;

    let sources: Vec<SourceModel> = self.open_sources(files, &mut report.findings)?;
    let places: Vec<String> = sources
      .iter()
      .flat_map(|it| &it.written)
      .map(SourceModel::format_place)
      .collect();
    let (banks, models): (Vec<SourceModel>, Vec<SourceModel>) = sources.into_iter().partition(SourceModel::is_bank);
    let banks: BankTreeImport<'_> = BankTreeImport {
      search: &self.search,
      destination: self.destination,
      banks: &banks,
      places: &places,
      format: self.format,
    };

    // Which models have a rig or user data is known once they are read, and a file of one that has none now is stale.
    let may_be_stale: Vec<String> = models
      .iter()
      .flat_map(|it| it.rig.iter().chain(&it.user_data).chain(&it.other))
      .map(SourceModel::format_place)
      .collect();

    WrittenFiles::new(self.destination)
      .with_files(places.iter().chain(&may_be_stale).map(String::as_str))
      .ensure_free(self.is_forced)?;
    banks.ensure_none_stale(self.is_forced)?;

    let mut standing_rigs: HashSet<String> = self.find_standing(&models, |it| it.rig.as_ref())?;
    let standing_sources: HashSet<String> = self.find_standing(&models, |it| Some(&it.whole))?;
    // Unforced, no file that a model there takes is replaced.
    let standing: Option<StandingDefinitions> = (self.is_forced && self.destination.is_dir())
      .then(|| StandingDefinitions::read(self.destination))
      .transpose()?;

    // One may be in another file since.
    standing_rigs.extend(standing.iter().flat_map(|it| it.list_rig_names()).map(String::from));

    let batch: StagedBatch = StagedBatch::default();
    let staging: ModelStaging<'_> = ModelStaging {
      destination: self.destination,
      batch: &batch,
    };
    let importer: XrayModelImport<'_> = XrayModelImport::new(&self.search, self.format);
    let outcomes: Vec<Result<ImportedModel, ModelImportFinding>> = models
      .par_iter()
      .map(|model| self.import_model(&importer, &staging, model))
      .collect::<XrfResult<_>>()?;
    let mut textures: BTreeMap<String, XrayAsset> = BTreeMap::new();
    let mut rigs: SharedRigs = SharedRigs::keeping(standing_rigs);
    let mut shared: SharedSources = SharedSources::keeping(standing_sources);
    // Places of files that a model imported now does not have.
    let mut stale: Vec<&XrayLogicalPath> = Vec::new();
    let mut written: Vec<&SourceModel> = Vec::new();
    let mut defined: BTreeSet<DefinitionKey> = BTreeSet::new();
    // Which models are variants is known once the ones before them are, and their files are staged by then.
    let mut unneeded: Vec<&XrayLogicalPath> = Vec::new();
    let mut texts: BTreeMap<XrayLogicalPath, String> = BTreeMap::new();

    for (source, outcome) in models.iter().zip(outcomes) {
      match outcome {
        Ok(mut model) => {
          let is_variant: bool = shared.share(&mut model);

          if is_variant {
            unneeded.extend(&source.written);
          }

          let rig: String = rigs.name_rig(&model);

          texts.insert(
            XrayModelImport::name_definitions(&model.path)?,
            model.format_definitions(&rig),
          );
          stale.extend(&source.other);
          written.push(source);
          defined.insert(DefinitionKey::new(ModelDefinition::KIND, &model.name));
          defined.extend(
            model
              .clip_set
              .iter()
              .map(|_| DefinitionKey::new(ClipSetDefinition::KIND, &model.name)),
          );

          match (&source.rig, model.format_rig().filter(|_| rig == model.name)) {
            (Some(place), Some(text)) => {
              texts.insert(place.clone(), text);
              defined.insert(DefinitionKey::new(RigDefinition::KIND, &rig));
              report.rigs += 1;
            }
            (Some(place), None) => stale.push(place),
            (None, _) => {}
          }

          match (&source.user_data, model.user_data.take()) {
            (Some(place), Some(text)) => {
              texts.insert(place.clone(), text);
              report.user_data += 1;
            }
            (Some(place), None) => stale.push(place),
            (None, _) => {}
          }

          textures.extend(
            std::mem::take(&mut model.textures)
              .into_iter()
              .map(|it| (SourceModel::format_place(it.get_logical_path()), it)),
          );
          report.add_model(model, is_variant)?;
        }
        Err(finding) => report.findings.push(finding),
      }
    }

    staging.discard(&unneeded);
    staging.stage_texts(&texts)?;
    report.textures = textures.len();

    if let Some(standing) = &standing {
      report.outdated_variants = Self::list_outdated_variants(standing, &written)?;
      report.dropped_definitions = Self::list_dropped_definitions(standing, &written, &defined)?;
    }

    let imported: Vec<&SourceModel> = banks.import(&staging, &mut report)?;

    if self.is_copying_textures {
      self.stage_textures(&batch, &textures)?;
    }

    let mut removed: BTreeMap<String, PathBuf> = banks.find_stale(&imported)?;

    removed.extend(self.find_files(&stale)?);

    Ok(StagedModelImport { batch, removed, report })
  }

  /// Opens `files` as sources. One whose name cannot be a place becomes a finding, and so does a motion bank that does
  /// not read or has the place of an earlier file, and any whose definitions would have the name or the file of
  /// another's.
  ///
  /// # Errors
  ///
  /// Returns an error when two models have one place.
  fn open_sources(
    &self,
    files: Vec<ModelSourceFile>,
    findings: &mut Vec<ModelImportFinding>,
  ) -> XrfResult<Vec<SourceModel>> {
    let opened: Vec<Result<SourceModel, ModelImportFinding>> = files
      .into_par_iter()
      .map(|file| {
        let source: String = file.format();

        SourceModel::open(&self.search, file, self.format)
          .map_err(|error| ModelImportFinding::new(source, error.to_string()))
      })
      .collect();
    let mut sources: Vec<SourceModel> = Vec::with_capacity(opened.len());
    // Files by the places they are written to.
    let mut taken: BTreeMap<String, String> = BTreeMap::new();
    // And by the names of their definitions.
    let mut named: BTreeMap<String, String> = BTreeMap::new();

    for source in opened {
      let source: SourceModel = match source {
        Ok(source) => source,
        Err(finding) => {
          findings.push(finding);

          continue;
        }
      };
      let file: String = source.file.format();
      let written: Vec<String> = source
        .written
        .iter()
        .chain(&source.rig)
        .map(SourceModel::format_place)
        .collect();

      if let Some((place, earlier)) = written.iter().find_map(|it| taken.get_key_value(it)) {
        let error: String = format!("{earlier} and {file} would both be written as {place}");

        // A model may still have the name of another's rig.
        if source.is_bank() || *place != SourceModel::format_place(&source.whole) {
          findings.push(ModelImportFinding::new(file, error));

          continue;
        }

        return Err(XrfError::invalid(error));
      }

      if let Some((name, earlier)) = source.names.iter().find_map(|it| named.get_key_value(it)) {
        findings.push(ModelImportFinding::new(
          file,
          format!("Its definitions would have the name {name}, as those of {earlier} do: rename one of the two"),
        ));

        continue;
      }

      taken.extend(written.into_iter().map(|it| (it, file.clone())));
      named.extend(source.names.iter().map(|it| (it.clone(), file.clone())));
      sources.push(source);
    }

    Ok(sources)
  }

  /// Lists the models of `standing` that take a file of one of `written` and are not among these, by that file.
  ///
  /// # Errors
  ///
  /// Returns an error when a file has no place for its definitions.
  fn list_outdated_variants(
    standing: &StandingDefinitions,
    written: &[&SourceModel],
  ) -> XrfResult<BTreeMap<String, Vec<String>>> {
    let own: HashSet<String> = written
      .iter()
      .map(|it| XrayModelImport::name_definitions(&it.whole).map(|it| SourceModel::format_place(&it)))
      .collect::<XrfResult<_>>()?;
    let files: HashSet<&XrayLogicalPath> = written
      .iter()
      .flat_map(|it| std::iter::once(&it.whole).chain(&it.other))
      .collect();
    let mut variants: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for (name, entry) in standing.list_models() {
      if let Some(source) = entry.get_text("source").and_then(|it| XrayLogicalPath::new(it).ok())
        && files.contains(&source)
        && !own.contains(&entry.locate("source").file.to_lowercase())
      {
        variants
          .entry(SourceModel::format_place(&source))
          .or_default()
          .push(String::from(name));
      }
    }

    Ok(variants)
  }

  /// Lists the definitions of `standing` in the files that the models of `written` replace or remove, but for those
  /// `defined` anew.
  ///
  /// # Errors
  ///
  /// Returns an error when a file has no place for its definitions.
  fn list_dropped_definitions(
    standing: &StandingDefinitions,
    written: &[&SourceModel],
    defined: &BTreeSet<DefinitionKey>,
  ) -> XrfResult<Vec<String>> {
    let mut files: BTreeSet<String> = written
      .iter()
      .map(|it| XrayModelImport::name_definitions(&it.whole).map(|it| SourceModel::format_place(&it)))
      .collect::<XrfResult<_>>()?;

    files.extend(written.iter().flat_map(|it| &it.rig).map(SourceModel::format_place));

    Ok(
      standing
        .list_defined_in(&files)
        .into_iter()
        .filter(|it| !defined.contains(it))
        .map(|it| it.to_string())
        .collect(),
    )
  }

  /// Finds the names of `models` whose file at the place that `get_place` tells is at the destination already, where
  /// others may use it.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed.
  fn find_standing(
    &self,
    models: &[SourceModel],
    get_place: impl Fn(&SourceModel) -> Option<&XrayLogicalPath>,
  ) -> XrfResult<HashSet<String>> {
    let (names, places): (Vec<&String>, Vec<String>) = models
      .iter()
      .flat_map(|it| it.names.iter().zip(get_place(it)))
      .map(|(name, place)| (name, SourceModel::format_place(place)))
      .unzip();
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(places.iter().map(String::as_str))
      .find_each()?;

    Ok(
      names
        .into_iter()
        .zip(standing)
        .filter(|(_, file)| file.is_some())
        .map(|(name, _)| name.clone())
        .collect(),
    )
  }

  /// Converts one model and stages it, or tells why it cannot be converted.
  ///
  /// # Errors
  ///
  /// Returns an error when the converted model cannot be written.
  fn import_model(
    &self,
    importer: &XrayModelImport<'_>,
    staging: &ModelStaging<'_>,
    source: &SourceModel,
  ) -> XrfResult<Result<ImportedModel, ModelImportFinding>> {
    let converted: XrfResult<ImportedModel> = source
      .file
      .read(&self.search)
      .and_then(|ogf| importer.import(ogf, &source.path));

    match converted {
      Ok(mut model) => {
        // Taken out, so that a run over a whole tree does not hold every model at once.
        staging.stage_content(&model.path, &std::mem::take(&mut model.content))?;

        Ok(Ok(model))
      }
      Err(error) => Ok(Err(ModelImportFinding::new(source.file.format(), error.to_string()))),
    }
  }

  /// Finds which of `places` have a file at the destination.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed.
  fn find_files(&self, places: &[&XrayLogicalPath]) -> XrfResult<BTreeMap<String, PathBuf>> {
    let places: Vec<String> = places.iter().map(|it| SourceModel::format_place(it)).collect();
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(places.iter().map(String::as_str))
      .find_each()?;

    Ok(
      places
        .into_iter()
        .zip(standing)
        .filter_map(|(place, file)| Some((place, file?)))
        .collect(),
    )
  }

  /// Stages a copy of each texture, by its place, that the destination does not hold yet.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture cannot be copied, or, unless forced, naming those the destination holds otherwise.
  fn stage_textures(&self, batch: &StagedBatch, textures: &BTreeMap<String, XrayAsset>) -> XrfResult {
    let standing: Vec<Option<PathBuf>> = WrittenFiles::new(self.destination)
      .with_files(textures.keys().map(String::as_str))
      .find_each()?;
    let copies: Vec<((&String, &XrayAsset), Option<PathBuf>)> = textures.iter().zip(standing).collect();
    let changed: Vec<Option<String>> = copies
      .into_par_iter()
      .map(|((place, texture), standing)| {
        let content: Vec<u8> = self.search.read_asset(texture)?;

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
