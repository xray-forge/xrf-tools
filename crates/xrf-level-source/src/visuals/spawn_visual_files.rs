use std::sync::Arc;

use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFormat;
use xrf_model_definition::{ModelDefinitions, ModelName, ModelSource};
use xrf_vfs::{XrayAsset, XrayAssetRules, XrayAssetType, XrayLogicalPath, XraySearch};

use crate::report::LevelReport;
use crate::visuals::SpawnVisuals;
use crate::visuals::authored_file::AuthoredFile;
use crate::visuals::visual_file::VisualFile;

/// Finds the files that the names of visuals stand for: X-Ray's own, or a glTF file by its name or its definition.
pub struct SpawnVisualFiles {
  /// Session's visuals, which hold the definitions.
  pub(crate) visuals: Arc<SpawnVisuals>,
  pub(crate) search: XraySearch,
  /// Level directory (`$level$`) holding compiled breakables; `None` for a scene.
  pub(crate) level: Option<XrayLogicalPath>,
}

impl SpawnVisualFiles {
  /// Returns whether a file or a definition is found for `name`, without reading the file.
  pub fn is_found(&self, name: &str) -> bool {
    self.find(name).is_ok()
  }

  /// Returns the glTF file that the definition of `name` names when it is not there, so that a placeholder is drawn;
  /// `None` for a visual whose file is there, or that is not found at all.
  pub fn find_missing_source(&self, name: &str) -> Option<String> {
    let VisualFile::Authored(AuthoredFile { path, .. }) = self.find(name).ok()? else {
      return None;
    };
    let is_there: bool = self.search.find(&path).is_ok_and(|asset| asset.is_some());

    (!is_there).then_some(path)
  }

  /// Returns the path of our shared model `name` when X-Ray's file in a root of higher priority is drawn in its place;
  /// `None` when ours is drawn or there is none.
  pub fn find_hidden_model(&self, name: &str) -> Option<String> {
    let rules: XrayAssetRules = XrayAssetType::Ogf.get_rules()?;
    let VisualFile::Xray(drawn) = self.find(name).ok()? else {
      return None;
    };

    // A level's own file is meant to be drawn before a shared one.
    if *drawn.get_logical_path() != rules.locate(name).ok()? {
      return None;
    }

    let authored: XrayLogicalPath = Self::locate_authored(rules, name)?;
    let hidden: XrayAsset = self
      .search
      .find_first(&Self::list_authored(&authored, self.find_source(&authored)))?;

    Some(String::from(hidden.get_logical_path().as_str()))
  }

  /// Finds a visual as `CModelPool::Instance_Load` does: in the level directory, then among the shared models. A name
  /// that is no valid level path is searched only among the shared ones.
  pub(crate) fn find(&self, name: &str) -> XrfResult<VisualFile> {
    let rules: XrayAssetRules = XrayAssetType::Ogf
      .get_rules()
      .ok_or_else(|| XrfError::invalid("visuals have no directory of their own"))?;
    let beside: Option<VisualFile> = self
      .level
      .as_ref()
      .and_then(|level| level.join(&rules.to_logical_path(name)).ok())
      .and_then(|ogf| self.find_model(&ogf, &ogf, None));

    match beside.or_else(|| self.find_shared_model(rules, name)) {
      Some(file) => Ok(file),
      None => self
        .search
        .resolve(XrayAssetType::Ogf, name)?
        .into_asset()
        .map(VisualFile::Xray)
        .ok_or_else(|| XrfError::invalid(format!("'{name}' resolves to no model in the mounted roots"))),
    }
  }

  /// Returns the definitions of models, read on first request.
  pub(crate) fn get_definitions(&self) -> &ModelDefinitions {
    self.visuals.get_or_read_definitions(|| self.read_definitions())
  }

  /// Finds the shared model that X-Ray calls `reference`: ours under [`ModelName::DIRECTORY`], by its definition too,
  /// or the file of X-Ray in its own directory.
  fn find_shared_model(&self, rules: XrayAssetRules, reference: &str) -> Option<VisualFile> {
    let authored: XrayLogicalPath = Self::locate_authored(rules, reference)?;

    self.find_model(&authored, &rules.locate(reference).ok()?, self.find_source(&authored))
  }

  /// Returns the place of our shared model that X-Ray calls `reference`, with X-Ray's extension.
  fn locate_authored(rules: XrayAssetRules, reference: &str) -> Option<XrayLogicalPath> {
    XrayLogicalPath::new(ModelName::DIRECTORY)
      .and_then(|it| it.join(&rules.to_logical_path(reference)))
      .ok()
  }

  /// Finds what the definition of the shared model at `authored` tells, if it has one.
  fn find_source(&self, authored: &XrayLogicalPath) -> Option<&ModelSource> {
    let name: String = ModelName::of_place(authored.as_str().rsplit_once('.')?.0);

    self.get_definitions().get(&name)
  }

  /// Lists the files that may give the model at `authored`, but for the extension: the definition `source` is from
  /// first, then a glTF file of each format.
  fn list_authored(authored: &XrayLogicalPath, source: Option<&ModelSource>) -> Vec<XrayLogicalPath> {
    let path: &str = authored.as_str();
    let stem: &str = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    let definition: Option<XrayLogicalPath> = source.and_then(|it| XrayLogicalPath::new(&it.definition).ok());
    let files = GltfFormat::ALL
      .into_iter()
      .filter_map(|format| XrayLogicalPath::new(&format!("{stem}.{}", format.get_extension())).ok());

    definition.into_iter().chain(files).collect()
  }

  /// Finds X-Ray's file at `ogf`, or an authored one that stands for it, at `authored` but for the extension. The
  /// highest-priority root with any of them answers. In one root what `source` tells comes first, X-Ray's file last.
  fn find_model(
    &self,
    authored: &XrayLogicalPath,
    ogf: &XrayLogicalPath,
    source: Option<&ModelSource>,
  ) -> Option<VisualFile> {
    let mut paths: Vec<XrayLogicalPath> = Self::list_authored(authored, source);

    paths.push(ogf.clone());

    let asset: XrayAsset = self.search.find_first(&paths)?;
    let found: &XrayLogicalPath = asset.get_logical_path();

    // A mod may replace the source's file alone, which leaves the definition in force.
    if let Some(source) = source
      && [&*source.definition, source.path.as_str()]
        .into_iter()
        .any(|path| XrayLogicalPath::new(path).is_ok_and(|it| it == *found))
    {
      return Some(VisualFile::Authored(AuthoredFile {
        path: source.path.clone(),
        material_remaps: source.material_remaps.clone(),
        rig: source.rig.clone(),
        clip_sets: source.clip_sets.clone(),
      }));
    }

    Some(if found == ogf {
      VisualFile::Xray(asset)
    } else {
      VisualFile::Authored(AuthoredFile {
        path: String::from(found.as_str()),
        ..AuthoredFile::default()
      })
    })
  }

  /// Reads the definitions of models. A file that does not read is logged, and the rest still count.
  fn read_definitions(&self) -> ModelDefinitions {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let definitions: ModelDefinitions = ModelDefinitions::read_layer(&self.search, &mut issues)
      .map(|layer| ModelDefinitions::read(&[layer], &mut issues))
      .inspect_err(LevelReport::unreadable_model_definitions)
      .unwrap_or_default();

    LevelReport::model_definition_issues(&issues);

    definitions
  }
}
