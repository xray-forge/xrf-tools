use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionLayer, DefinitionTree,
};
use xrf_error::XrfResult;
use xrf_game_definition::DefinitionKind;
use xrf_game_state::{GameDefinitions, LevelDefinitions, PlacementKind};
use xrf_level_source::{SpawnVisualReader, SpawnVisuals};
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::XraySearch;

use crate::host::game_file_system::GameFileSystem;

/// Check that the models which definitions name have their files, and that X-Ray's file does not hide ours.
pub(crate) struct GameModelCheck {
  search: XraySearch,
  /// Definitions of models, read once for every reader.
  visuals: Arc<SpawnVisuals>,
  /// Readers by the level whose own directory comes first; `None` for the shared models alone.
  readers: BTreeMap<Option<String>, SpawnVisualReader>,
  issues: DefinitionIssues,
}

impl GameModelCheck {
  /// Field that names a model, in a definition of any kind.
  const FIELD: &'static str = "visual";

  /// Checks the definition files of `files`, those of each of `levels` too. What does not read is left out, as the
  /// check of the definitions reports it.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched or a file cannot be read.
  pub(crate) fn run(files: &GameFileSystem, levels: &LevelDefinitions) -> XrfResult<DefinitionIssues> {
    let mut check: Self = Self {
      search: files.search()?,
      visuals: Arc::new(SpawnVisuals::new()),
      readers: BTreeMap::new(),
      issues: DefinitionIssues::default(),
    };

    check.check_layer(files.read_definitions()?);

    for level in levels.list_names() {
      check.check_layer(files.read_level_definitions(level)?);
    }

    check.issues.sort();

    Ok(check.issues)
  }

  /// Checks every definition of `layer`.
  fn check_layer(&mut self, layer: DefinitionLayer) {
    let tree: DefinitionTree = DefinitionTree::read(
      &[layer],
      &GameDefinitions::list_kinds().collect_parts(),
      &mut DefinitionIssues::default(),
    );

    for kind in tree.list_kinds() {
      for (name, entry) in tree.list_kind(kind) {
        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        for (path, _) in entry.list_fields() {
          if path.rsplit('.').next() == Some(Self::FIELD) {
            self.check_field(&key, entry, path);
          }
        }
      }
    }
  }

  /// Checks the model that the field at `path` of `entry`, the definition `key`, names.
  fn check_field(&mut self, key: &DefinitionKey, entry: &DefinitionEntry, path: &str) {
    let Some(model) = entry.get_text(path).map(str::trim).filter(|model| !model.is_empty()) else {
      return;
    };

    let level: Option<&str> = Self::find_level(key);
    let reader: &SpawnVisualReader = self.readers.entry(level.map(String::from)).or_insert_with(|| {
      SpawnVisualReader::new(
        Arc::clone(&self.visuals),
        self.search.clone(),
        XrayTextureScope::shared(),
      )
      .beside(level.and_then(|level| GameFileSystem::create_level_source(level).get_logical_directory()))
    });

    if let Some(message) = Self::describe(reader, model, level) {
      self
        .issues
        .push(DefinitionIssue::of_field(entry.locate(path), key, path, message).into_warning());
    }
  }

  /// Returns the level of the definition `key`, whose own directory may hold its model; `None` for one of no level.
  fn find_level(key: &DefinitionKey) -> Option<&str> {
    (key.kind == PlacementKind::NAME)
      .then(|| key.name.split_once('.'))
      .flatten()
      .map(|(level, _)| level)
  }

  /// Describes what is wrong with `model`, named by a definition of `level`; `None` when it is drawn as it should be.
  fn describe(reader: &SpawnVisualReader, model: &str, level: Option<&str>) -> Option<String> {
    if let Some(source) = reader.get_files().find_missing_source(model) {
      return Some(format!(
        "'{model}' is drawn as a box, since its definition names {source}, which is not there"
      ));
    }

    if reader.get_files().is_found(model) {
      return reader
        .get_files()
        .find_hidden_model(model)
        .map(|hidden| format!("'{model}' is drawn from X-Ray's file in a root of higher priority than {hidden}"));
    }

    let beside: String = level
      .map(|level| format!(", nor beside the level '{level}'"))
      .unwrap_or_default();
    // A model is named without the extension of its file.
    let advice: String = model
      .rsplit_once('.')
      .filter(|(stem, _)| reader.get_files().is_found(stem))
      .map(|(stem, _)| format!("; did you mean '{stem}'?"))
      .unwrap_or_default();

    Some(format!(
      "'{model}' has no file under models or meshes{beside}, so nothing is drawn{advice}"
    ))
  }
}
