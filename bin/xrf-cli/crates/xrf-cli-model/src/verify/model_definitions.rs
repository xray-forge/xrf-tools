use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer,
  DefinitionLocation, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, ModelName, ModelSchemas, RigDefinition};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::model_file::ModelFile;
use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definition_file::ModelDefinitionFile;
use crate::verify::model_rig::ModelRig;

/// Definitions of the models of a tree and of the roots below it, checked against their schemas.
pub(crate) struct ModelDefinitions {
  tree: DefinitionTree,
  /// Models and clip sets by the glTF file they name.
  sources: HashMap<XrayLogicalPath, Vec<DefinitionKey>>,
  issues: DefinitionIssues,
  /// Places of the definition files.
  files: Vec<String>,
  /// Those of [`Self::files`] that are where the game does not look.
  unread: Vec<String>,
}

impl ModelDefinitions {
  /// Reads the definitions that `search` finds as the game does, in one layer, where a file of a higher root hides one
  /// of its path below. Those under `tree` are named by their place in it, and the others by their whole path.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(tree: &Path, search: &XraySearch) -> XrfResult<Self> {
    let schemas: LtxSchemaSet = ModelSchemas::create();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let read: Vec<XrfResult<Option<ModelDefinitionFile>>> = search
      .list_files()
      .par_iter()
      .filter(|asset| asset.get_logical_path().has_extension(XrayExtension::Ltx))
      .map(|asset| Self::read_file(tree, search, asset))
      .collect();
    // In order, so that the first of several faults is the one returned.
    let read: Vec<ModelDefinitionFile> = read
      .into_iter()
      .filter_map(XrfResult::transpose)
      .collect::<XrfResult<_>>()?;
    let files: Vec<String> = read.iter().map(|it| it.source.path.clone()).collect();
    let unread: Vec<String> = read
      .iter()
      .filter(|it| !it.is_in_place)
      .map(|it| it.source.path.clone())
      .collect();
    let layer: DefinitionLayer = DefinitionLayer {
      files: read.into_iter().map(|it| it.source).collect(),
    };
    let mut definitions: DefinitionTree =
      DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

    DefinitionTreeChecker::check(&mut definitions, &schemas, &mut issues);
    issues.sort();

    Ok(Self {
      sources: Self::index_sources(&definitions),
      tree: definitions,
      issues,
      files,
      unread,
    })
  }

  /// Reads the definition file `asset`, or returns `None` for an `.ltx` of anything else.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be read.
  fn read_file(tree: &Path, search: &XraySearch, asset: &XrayAsset) -> XrfResult<Option<ModelDefinitionFile>> {
    let is_in_place: bool = matches!(
      asset.get_logical_path().strip_prefix(ModelSchemas::DIRECTORY),
      Ok(Some(_))
    );
    let bytes: Vec<u8> = search.read_asset(asset)?;

    if !is_in_place && !ModelSchemas::is_definition_file(&bytes) {
      return Ok(None);
    }

    Ok(Some(ModelDefinitionFile {
      source: DefinitionSource {
        path: Self::format_place(asset, tree)?,
        bytes,
      },
      is_in_place,
    }))
  }

  /// Lists the models and the clip sets by the glTF file that each names as its source.
  fn index_sources(tree: &DefinitionTree) -> HashMap<XrayLogicalPath, Vec<DefinitionKey>> {
    let mut sources: HashMap<XrayLogicalPath, Vec<DefinitionKey>> = HashMap::default();

    for kind in [ModelDefinition::KIND, ClipSetDefinition::KIND] {
      for (name, entry) in tree.list_kind(kind) {
        if let Some(source) = entry.get_text("source").and_then(|it| XrayLogicalPath::new(it).ok()) {
          sources.entry(source).or_default().push(DefinitionKey::new(kind, name));
        }
      }
    }

    sources
  }

  pub(crate) fn get_tree(&self) -> &DefinitionTree {
    &self.tree
  }

  /// Returns whether a definition file is of the check of `scope`.
  pub(crate) fn has_file(&self, scope: &DefinitionScope<'_>) -> bool {
    self.files.iter().any(|it| scope.covers_file(it))
  }

  /// Returns how many models have their header in `scope`.
  pub(crate) fn count_models(&self, scope: &DefinitionScope<'_>) -> usize {
    self
      .list_models()
      .filter(|(name, it)| {
        scope.covers(
          &DefinitionKey::new(ModelDefinition::KIND, name),
          &it.get_location().file,
        )
      })
      .count()
  }

  /// Returns the definitions that tell of `models`: those whose source is one of them or whose name is that of one, by
  /// which the game finds them, and the rigs of these. One that did not read far enough to be here is among them by its
  /// name.
  pub(crate) fn list_describing(&self, models: &[ModelFile]) -> BTreeSet<DefinitionKey> {
    let mut keys: BTreeSet<DefinitionKey> = models
      .iter()
      .filter_map(|it| it.place.as_str().rsplit_once('.'))
      .map(|(stem, _)| ModelName::of_place(stem))
      .flat_map(|name| ModelSchemas::KINDS.map(|kind| DefinitionKey::new(kind, &name)))
      .collect();

    keys.extend(
      models
        .iter()
        .filter_map(|it| self.sources.get(&it.place))
        .flatten()
        .cloned(),
    );

    let rigs: Vec<DefinitionKey> = keys
      .iter()
      .filter(|it| it.kind != RigDefinition::KIND)
      .filter_map(|it| self.tree.get(it)?.get_text("rig"))
      .map(|it| DefinitionKey::new(RigDefinition::KIND, it))
      .collect();

    keys.extend(rigs);
    keys
  }

  /// Returns the places of the files with a line of one of `keys`.
  pub(crate) fn list_files_of(&self, keys: &BTreeSet<DefinitionKey>) -> BTreeSet<&str> {
    keys
      .iter()
      .filter_map(|it| self.tree.get(it))
      .flat_map(Self::list_lines)
      .map(|it| &*it.file)
      .collect()
  }

  /// Returns the places of the definition files that are where the game does not look.
  pub(crate) fn list_unread(&self) -> &[String] {
    &self.unread
  }

  /// Returns the files of the further roots that do not parse, by their whole paths.
  pub(crate) fn list_unparsed_elsewhere(&self) -> BTreeSet<&str> {
    self
      .issues
      .iter()
      .filter(|it| it.key.is_none() && !DefinitionScope::is_in_tree(&it.location.file))
      .map(|it| &*it.location.file)
      .collect()
  }

  /// Returns the issues that the schemas find in `scope`. A file of the tree that does not parse is always one, since
  /// it may hold any definition.
  pub(crate) fn list_issues(&self, scope: &DefinitionScope<'_>) -> impl Iterator<Item = &DefinitionIssue> {
    self.issues.iter().filter(|it| match &it.key {
      Some(key) => scope.covers(key, &it.location.file),
      None => DefinitionScope::is_in_tree(&it.location.file),
    })
  }

  /// Returns the clip sets of the file at `place`.
  pub(crate) fn list_clip_sets(&self, place: &XrayLogicalPath) -> Vec<ClipSetUse<'_>> {
    self
      .list_sources(ClipSetDefinition::KIND, place)
      .map(|(name, entry)| ClipSetUse::new(name, entry))
      .collect()
  }

  /// Returns the rigs of the models of the file at `place`, each with its bones.
  pub(crate) fn list_rigs(&self, place: &XrayLogicalPath) -> BTreeMap<&str, Vec<&str>> {
    self
      .list_sources(ModelDefinition::KIND, place)
      .filter_map(|(_, entry)| self.find_rig(entry))
      .map(|rig| (rig.name, rig.entry.list_names(RigDefinition::BONES)))
      .collect()
  }

  /// Returns whether a model has the file at `place` as its source.
  pub(crate) fn has_model(&self, place: &XrayLogicalPath) -> bool {
    self.list_sources(ModelDefinition::KIND, place).next().is_some()
  }

  /// Returns the rig that `model` names, if it is declared.
  pub(crate) fn find_rig<'a>(&'a self, model: &'a DefinitionEntry) -> Option<ModelRig<'a>> {
    let name: &str = model.get_text("rig")?;

    Some(ModelRig {
      name,
      entry: self.tree.get(&DefinitionKey::new(RigDefinition::KIND, name))?,
    })
  }

  /// Returns every model by its name.
  pub(crate) fn list_models(&self) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self.tree.list_kind(ModelDefinition::KIND)
  }

  /// Names a file by its place in `tree`, or by its whole path when it is elsewhere.
  ///
  /// # Errors
  ///
  /// Returns an error when the working directory, which a path of a further root may start from, is not known.
  fn format_place(asset: &XrayAsset, tree: &Path) -> XrfResult<String> {
    let path: PathBuf = asset
      .to_physical_path()
      .unwrap_or_else(|| Path::new(&asset.format_container()).join(asset.get_logical_path().as_str()));

    // By its root, as a further one may be given by a way through `tree`, such as `mod/../game`.
    Ok(match path.strip_prefix(tree) {
      Ok(place) if asset.get_root() == Some(tree) => xrf_fs::format_portable_path(place),
      _ => xrf_fs::format_portable_path(&xrf_fs::resolve_absolute_path(&path)?),
    })
  }

  /// Returns the definitions of `kind` whose source is the file at `place`.
  fn list_sources(&self, kind: &str, place: &XrayLogicalPath) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self
      .sources
      .get(place)
      .into_iter()
      .flatten()
      .filter(move |it| it.kind == kind)
      .filter_map(|it| Some((it.name.as_str(), self.tree.get(it)?)))
  }

  /// Lists the lines of a definition: its header, and its fields, which a patch may write in another file.
  pub(crate) fn list_lines(entry: &DefinitionEntry) -> impl Iterator<Item = &DefinitionLocation> {
    std::iter::once(entry.get_location()).chain(entry.list_fields().map(|(_, field)| &field.location))
  }
}
