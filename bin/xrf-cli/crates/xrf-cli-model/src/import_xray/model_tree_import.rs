use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_definition::DefinitionKey;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, WrittenFiles, format_path};
use xrf_gltf::GltfFormat;
use xrf_job::parallel::prelude::*;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, RigDefinition};
use xrf_model_xray_import::{ImportedModel, SharedRigs, SharedSources, XrayModelImport};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayRootProbe, XraySearch};

use crate::import_xray::bank_tree_import::BankTreeImport;
use crate::import_xray::model_import_finding::ModelImportFinding;
use crate::import_xray::model_import_report::ModelImportReport;
use crate::import_xray::model_staging::ModelStaging;
use crate::import_xray::source_model::SourceModel;
use crate::model_search::ModelSearch;
use crate::verify::model_definitions::ModelDefinitions;

/// Imports the X-Ray models and motion banks of one game data tree into a directory laid out as a tree of its own.
pub(crate) struct ModelTreeImport<'a> {
  pub(crate) destination: &'a Path,
  /// Roots searched for textures, motion banks and skeletons after the models' own tree.
  pub(crate) roots: &'a [PathBuf],
  /// Form of the written models and clips.
  pub(crate) format: GltfFormat,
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

    let sources: Vec<SourceModel> = self.place_models(files, source, tree.as_deref(), &mut report.findings)?;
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
    let standing: Option<ModelDefinitions> = (self.is_forced && self.destination.is_dir())
      .then(|| ModelDefinitions::read(self.destination, &ModelSearch::open(Some(self.destination), &[])?))
      .transpose()?;

    // One may be in another file since.
    standing_rigs.extend(standing.iter().flat_map(|it| it.list_rig_names()).map(String::from));

    let search: XraySearch = ModelSearch::open(tree.as_deref(), self.roots)?;
    let batch: StagedBatch = StagedBatch::default();
    let staging: ModelStaging<'_> = ModelStaging {
      destination: self.destination,
      batch: &batch,
    };
    let importer: XrayModelImport<'_> = XrayModelImport::new(&search, self.format);
    let outcomes: Vec<Result<ImportedModel, ModelImportFinding>> = models
      .par_iter()
      .map(|model| Self::import_model(&importer, &staging, model))
      .collect::<XrfResult<_>>()?;
    let mut textures: BTreeMap<String, XrayAsset> = BTreeMap::new();
    let mut rigs: SharedRigs = SharedRigs::keeping(standing_rigs);
    let mut shared: SharedSources = SharedSources::keeping(standing_sources);
    // Places of files that a model imported now does not have.
    let mut stale: Vec<&XrayLogicalPath> = Vec::new();
    let mut written: Vec<&SourceModel> = Vec::new();
    let mut defined: BTreeSet<DefinitionKey> = BTreeSet::new();

    for (source, outcome) in models.iter().zip(outcomes) {
      match outcome {
        Ok(mut model) => {
          let is_variant: bool = shared.share(&mut model);

          if is_variant {
            // Known once the models before it are, and staged by then.
            source.written.iter().for_each(|it| staging.discard(it));
            report.variants += 1;
          }

          let rig: String = rigs.name_rig(&model);

          staging.stage(
            &XrayModelImport::name_definitions(&model.path)?,
            model.format_definitions(&rig).as_bytes(),
          )?;
          stale.extend(&source.other);
          written.push(source);
          defined.insert(ModelDefinitions::create_key(ModelDefinition::KIND, &model.name));
          defined.extend(
            model
              .clip_set
              .iter()
              .map(|_| ModelDefinitions::create_key(ClipSetDefinition::KIND, &model.name)),
          );

          match (&source.rig, model.format_rig().filter(|_| rig == model.name)) {
            (Some(place), Some(text)) => {
              staging.stage(place, text.as_bytes())?;
              defined.insert(ModelDefinitions::create_key(RigDefinition::KIND, &rig));
              report.rigs += 1;
            }
            (Some(place), None) => stale.push(place),
            (None, _) => {}
          }

          match (&source.user_data, &model.user_data) {
            (Some(place), Some(text)) => {
              staging.stage(place, text.as_bytes())?;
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

          // The file of a variant has the same, and is told of already.
          if !is_variant && !model.skipped_shapes.is_empty() {
            report
              .skipped_shapes
              .insert(SourceModel::format_place(&model.path), model.skipped_shapes);
          }

          if !model.skipped_joints.is_empty() {
            report.skipped_joints.insert(
              SourceModel::format_place(&XrayModelImport::name_definitions(&model.path)?),
              model.skipped_joints,
            );
          }

          if !is_variant && !model.skipped_translations.is_empty() {
            report
              .skipped_translations
              .insert(SourceModel::format_place(&model.path), model.skipped_translations);
          }

          if !is_variant && model.repaired_vertices > 0 {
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

    if let Some(standing) = &standing {
      report.outdated_variants = Self::list_outdated_variants(standing, &written)?;
      report.dropped_definitions = Self::list_dropped_definitions(standing, &written, &defined)?;
    }

    let imported: Vec<&SourceModel> = banks.import(&search, &staging, &mut report)?;

    self.stage_textures(&search, &batch, &textures)?;
    batch.publish()?;
    report.removed = banks.remove_stale(&imported)?;
    report.removed.extend(self.remove_files(&stale)?);

    Ok(report)
  }

  /// Finds each source's place in `tree`, or below X-Ray's `meshes` as it is below `source` when it sits in none. One
  /// whose name cannot be a place becomes a finding, and so does a motion bank that does not read or has the place of
  /// an earlier file, and any whose definitions would have the name or the file of another's.
  ///
  /// # Errors
  ///
  /// Returns an error when a source is outside `tree`, or two models have one place.
  pub(crate) fn place_models(
    &self,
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
        SourceModel::open(file.clone(), &place, self.format)
          .map_err(|error| ModelImportFinding::new(&file, error.to_string()))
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
      let written: Vec<String> = source
        .written
        .iter()
        .chain(&source.rig)
        .map(SourceModel::format_place)
        .collect();

      if let Some((place, earlier)) = written.iter().find_map(|it| taken.get_key_value(it)) {
        let error: String = format!(
          "{} and {} would both be written as {place}",
          format_path(earlier),
          format_path(&source.file)
        );

        // A model may still have the name of another's rig.
        if source.is_bank() || *place != SourceModel::format_place(&source.whole) {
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

  /// Lists the models of `standing` that take a file of one of `written` and are not among these, by that file.
  ///
  /// # Errors
  ///
  /// Returns an error when a file has no place for its definitions.
  fn list_outdated_variants(
    standing: &ModelDefinitions,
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
    standing: &ModelDefinitions,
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
    importer: &XrayModelImport<'_>,
    staging: &ModelStaging<'_>,
    source: &SourceModel,
  ) -> XrfResult<Result<ImportedModel, ModelImportFinding>> {
    let converted: XrfResult<ImportedModel> =
      xrf_fs::read_file(&source.file, "Model was not read").and_then(|ogf| importer.import(ogf, &source.path));

    match converted {
      Ok(mut model) => {
        // Taken out, so that a run over a whole tree does not hold every model at once.
        staging.stage_content(&model.path, &std::mem::take(&mut model.content))?;

        Ok(Ok(model))
      }
      Err(error) => Ok(Err(ModelImportFinding::new(&source.file, error.to_string()))),
    }
  }

  /// Removes the files at `places` that an earlier import wrote, and returns where they were.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be listed or a file cannot be removed.
  fn remove_files(&self, places: &[&XrayLogicalPath]) -> XrfResult<Vec<String>> {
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
