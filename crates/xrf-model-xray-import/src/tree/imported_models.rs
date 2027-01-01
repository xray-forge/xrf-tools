use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_definition::DefinitionKey;
use xrf_error::XrfResult;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, RigDefinition};
use xrf_vfs::{XrayAsset, XrayLogicalPath};

use crate::definition::shared_rigs::SharedRigs;
use crate::definition::shared_sources::SharedSources;
use crate::imported_model::ImportedModel;
use crate::tree::model_import_report::ModelImportReport;
use crate::tree::source_model::SourceModel;
use crate::xray_model_import::XrayModelImport;

/// Converted models of a tree, put together in their order: what each shares with the ones before it, and the files
/// that come of them all.
#[derive(Default)]
pub(crate) struct ImportedModels<'a> {
  rigs: SharedRigs,
  sources: SharedSources,
  /// Models added.
  pub(crate) written: Vec<&'a SourceModel>,
  /// Texts to write by their places: definitions, rigs and user data.
  pub(crate) texts: BTreeMap<XrayLogicalPath, String>,
  /// Definitions in those texts.
  pub(crate) defined: BTreeSet<DefinitionKey>,
  /// Textures the models name, by place.
  pub(crate) textures: BTreeMap<String, XrayAsset>,
  /// Staged files that are not needed. Which models are variants is known once the ones before them are, and their files
  /// are staged by then.
  pub(crate) unneeded: Vec<&'a XrayLogicalPath>,
  /// Places of files that a model imported now does not have.
  pub(crate) stale: Vec<&'a XrayLogicalPath>,
}

impl<'a> ImportedModels<'a> {
  /// Creates a set without models, where those that `rigs` and `sources` name keep a rig and a glTF file of their own.
  pub(crate) fn keeping(rigs: HashSet<String>, sources: HashSet<String>) -> Self {
    Self {
      rigs: SharedRigs::keeping(rigs),
      sources: SharedSources::keeping(sources),
      ..Self::default()
    }
  }

  /// Adds `model`, converted from `source`, and counts it in `report`.
  ///
  /// # Errors
  ///
  /// Returns an error when the model has no place for its definitions.
  pub(crate) fn add(
    &mut self,
    source: &'a SourceModel,
    mut model: ImportedModel,
    report: &mut ModelImportReport,
  ) -> XrfResult {
    let is_variant: bool = self.sources.share(&mut model);

    if is_variant {
      self.unneeded.extend(&source.written);
    }

    let rig: String = self.rigs.name_rig(&model);

    self.texts.insert(
      XrayModelImport::name_definitions(&model.path)?,
      model.format_definitions(&rig),
    );
    self
      .defined
      .insert(DefinitionKey::new(ModelDefinition::KIND, &model.name));

    if model.clip_set.is_some() {
      self
        .defined
        .insert(DefinitionKey::new(ClipSetDefinition::KIND, &model.name));
    }

    if self.add_text(source.rig.as_ref(), model.format_rig().filter(|_| rig == model.name)) {
      self.defined.insert(DefinitionKey::new(RigDefinition::KIND, &rig));
      report.rigs += 1;
    }

    if self.add_text(source.user_data.as_ref(), model.user_data.take()) {
      report.user_data += 1;
    }

    self.textures.extend(
      std::mem::take(&mut model.textures)
        .into_iter()
        .map(|it| (SourceModel::format_place(it.get_logical_path()), it)),
    );
    self.stale.extend(&source.other);
    self.written.push(source);

    report.add_model(model, is_variant)
  }

  /// Adds the `text` to write at `place`, and returns whether there is one. Without it, a file there is stale.
  fn add_text(&mut self, place: Option<&'a XrayLogicalPath>, text: Option<String>) -> bool {
    let Some(place) = place else {
      return false;
    };
    let is_written: bool = text.is_some();

    match text {
      Some(text) => {
        self.texts.insert(place.clone(), text);
      }
      None => self.stale.push(place),
    }

    is_written
  }
}
