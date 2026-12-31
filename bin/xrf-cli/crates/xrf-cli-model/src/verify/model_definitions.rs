use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer,
  DefinitionLocation, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_gltf::GltfFormat;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, ModelName, ModelSchemas, RigDefinition};
use xrf_report::Finding;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::model_file::ModelFile;
use crate::verify::check::clip_set_players::ClipSetPlayers;
use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::check::name_list::NameList;
use crate::verify::check::scoped_lines::ScopedLines;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definition_file::ModelDefinitionFile;
use crate::verify::model_rule::ModelRule;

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

    Ok(
      (is_in_place || ModelSchemas::is_definition_file(&bytes)).then(|| ModelDefinitionFile {
        source: DefinitionSource {
          path: Self::format_place(asset, tree),
          bytes,
        },
        is_in_place,
      }),
    )
  }

  /// Lists the models and the clip sets by the glTF file that each names as its source.
  fn index_sources(tree: &DefinitionTree) -> HashMap<XrayLogicalPath, Vec<DefinitionKey>> {
    let mut sources: HashMap<XrayLogicalPath, Vec<DefinitionKey>> = HashMap::default();

    for kind in [ModelDefinition::KIND, ClipSetDefinition::KIND] {
      for (name, entry) in tree.list_kind(kind) {
        if let Some(source) = entry.get_text("source").and_then(|it| XrayLogicalPath::new(it).ok()) {
          sources.entry(source).or_default().push(Self::create_key(kind, name));
        }
      }
    }

    sources
  }

  /// Returns whether a definition file is of the check of `scope`.
  pub(crate) fn has_file(&self, scope: &DefinitionScope<'_>) -> bool {
    self.files.iter().any(|it| scope.covers_file(it))
  }

  /// Returns how many models have their header in `scope`.
  pub(crate) fn count_models(&self, scope: &DefinitionScope<'_>) -> usize {
    self
      .list_models()
      .filter(|(name, it)| scope.covers(&Self::create_key(ModelDefinition::KIND, name), &it.get_location().file))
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
      .flat_map(|name| ModelSchemas::KINDS.map(|kind| Self::create_key(kind, &name)))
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
      .map(|it| Self::create_key(RigDefinition::KIND, it))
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

  /// Returns the names of the rigs.
  pub(crate) fn list_rig_names(&self) -> impl Iterator<Item = &str> {
    self.tree.list_kind(RigDefinition::KIND).map(|(name, _)| name)
  }

  /// Returns the definitions that have their header in one of `files`, by their places in lower case.
  pub(crate) fn list_defined_in(&self, files: &BTreeSet<String>) -> Vec<DefinitionKey> {
    ModelSchemas::KINDS
      .into_iter()
      .flat_map(|kind| self.tree.list_kind(kind).map(move |(name, entry)| (kind, name, entry)))
      .filter(|(_, _, entry)| files.contains(&entry.get_location().file.to_lowercase()))
      .map(|(kind, name, _)| Self::create_key(kind, name))
      .collect()
  }

  /// Creates the key of the definition `name` of `kind`.
  pub(crate) fn create_key(kind: &str, name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(kind),
      name: String::from(name),
    }
  }

  /// Reports the definition files of `scope` that the game does not read.
  pub(crate) fn check_places(&self, scope: &DefinitionScope<'_>, findings: &mut Vec<Finding>) {
    findings.extend(self.unread.iter().filter(|it| scope.covers_file(it)).map(|it| {
      ModelRule::UnreadDefinition
        .report(format!(
          "the game reads the definitions of models under {} alone",
          ModelSchemas::DIRECTORY
        ))
        .with_subject(Some(it.clone()))
    }));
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
      .map(|(name, rig)| (name, rig.list_names("bones")))
      .collect()
  }

  /// Returns whether a model has the file at `place` as its source.
  pub(crate) fn has_model(&self, place: &XrayLogicalPath) -> bool {
    self.list_sources(ModelDefinition::KIND, place).next().is_some()
  }

  /// Returns every model by its name.
  pub(crate) fn list_models(&self) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self.tree.list_kind(ModelDefinition::KIND)
  }

  /// Checks what lines of `scope` say of other definitions, which no schema does.
  pub(crate) fn check_names(&self, search: &XraySearch, scope: &DefinitionScope<'_>, findings: &mut Vec<Finding>) {
    // What seems missing may be in a file that does not read.
    if !self.tree.is_complete() {
      let unread: BTreeSet<String> = self
        .issues
        .iter()
        .filter(|it| it.key.is_none() && !DefinitionScope::is_in_tree(&it.location.file))
        .map(|it| it.location.file.to_string())
        .collect();

      if !unread.is_empty() {
        findings.push(ModelRule::UncheckedNames.report(format!(
          "what definitions say of each other was not checked, as these files do not read: {}",
          NameList(&Vec::from_iter(unread))
        )));
      }

      return;
    }

    let players: ClipSetPlayers<'_> = ClipSetPlayers::new(&self.tree);
    let mut lines: ScopedLines<'_> = ScopedLines::new(scope);

    for (name, entry) in self.tree.list_kind(ModelDefinition::KIND) {
      let key: DefinitionKey = Self::create_key(ModelDefinition::KIND, name);
      let missing: &[String] = players.list_missing(name);

      if scope.covers(&key, &entry.locate("source").file) {
        Self::check_source(search, &key, entry, findings);
      }

      if !missing.is_empty() && scope.covers(&key, &entry.locate("clip_sets").file) {
        findings.push(Self::locate(
          ModelRule::MissingClipSet,
          entry.locate("clip_sets"),
          format!("[{key}] clip_sets: nothing declares {}", NameList(missing)),
        ));
      }
    }

    for (name, entry) in self.tree.list_kind(ClipSetDefinition::KIND) {
      let key: DefinitionKey = Self::create_key(ClipSetDefinition::KIND, name);

      if scope.covers(&key, &entry.locate("source").file) {
        Self::check_source(search, &key, entry, findings);
      }

      self.check_masks(&key, entry, players.list_models(name), &mut lines, findings);
    }

    for (name, entry) in self.tree.list_kind(RigDefinition::KIND) {
      Self::check_mask_bones(&Self::create_key(RigDefinition::KIND, name), entry, scope, findings);
    }
  }

  /// Names a file by its place in `tree`, or by its whole path when it is elsewhere.
  fn format_place(asset: &XrayAsset, tree: &Path) -> String {
    let path: PathBuf = asset
      .to_physical_path()
      .unwrap_or_else(|| Path::new(&asset.format_container()).join(asset.get_logical_path().as_str()));

    xrf_fs::format_portable_path(path.strip_prefix(tree).unwrap_or(&path))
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

  fn find_rig<'a>(&'a self, model: &'a DefinitionEntry) -> Option<(&'a str, &'a DefinitionEntry)> {
    let name: &str = model.get_text("rig")?;

    Some((name, self.tree.get(&Self::create_key(RigDefinition::KIND, name))?))
  }

  /// Creates the finding that the line at `location` breaks a rule.
  pub(crate) fn locate(rule: ModelRule, location: &DefinitionLocation, message: String) -> Finding {
    rule.report(message).with_subject(Some(location.to_string()))
  }

  fn check_source(search: &XraySearch, key: &DefinitionKey, entry: &DefinitionEntry, findings: &mut Vec<Finding>) {
    // The schema reports one that is not written.
    let Some(source) = entry.get_text("source") else {
      return;
    };

    let fault: &str = if !matches!(search.find(source), Ok(Some(_))) {
      "there is no"
    } else if GltfFormat::find_by_path(Path::new(source)).is_none() {
      "it is no glTF file:"
    } else {
      return;
    };

    findings.push(Self::locate(
      ModelRule::MissingSource,
      entry.locate("source"),
      format!("[{key}] source: {fault} {source}"),
    ));
  }

  /// Reports masks of the clip set `key` that the rig of one of `models`, which play it, does not have, when a line of
  /// any of the three is in scope. A model without a rig has none.
  fn check_masks<'a>(
    &'a self,
    key: &DefinitionKey,
    entry: &'a DefinitionEntry,
    models: &[&str],
    lines: &mut ScopedLines<'a>,
    findings: &mut Vec<Finding>,
  ) {
    let masks: BTreeSet<&str> = ClipSetUse::new(&key.name, entry).collect_field("mask");

    if masks.is_empty() {
      return;
    }

    let mut checked: BTreeSet<Option<&str>> = BTreeSet::new();

    for name in models {
      let model: DefinitionKey = Self::create_key(ModelDefinition::KIND, name);
      let Some(player) = self.tree.get(&model) else {
        continue;
      };
      let rig: Option<(&str, &DefinitionEntry)> = self.find_rig(player);
      let rig_name: Option<&str> = rig.map(|(rig, _)| rig);

      // The schema reports a rig that nothing declares.
      if checked.contains(&rig_name) || rig.is_none() && player.holds("rig") {
        continue;
      }

      let Some(location) = lines
        .find(key.clone(), entry)
        .or_else(|| lines.find(model, player))
        .or_else(|| rig.and_then(|(rig, it)| lines.find(Self::create_key(RigDefinition::KIND, rig), it)))
      else {
        continue;
      };

      checked.insert(rig_name);

      let missing: Vec<String> = masks
        .iter()
        .filter(|mask| !rig.is_some_and(|(_, it)| it.holds(&format!("masks.{mask}"))))
        .map(|it| String::from(*it))
        .collect();

      if !missing.is_empty() {
        let missing: NameList<'_> = NameList(&missing);

        findings.push(Self::locate(
          ModelRule::MissingMask,
          location,
          match rig_name {
            Some(rig) => format!("[{key}] mask: the rig {rig} of a model that plays it has no {missing}"),
            None => format!("[{key}] mask: the model {name} plays it and names no rig, which would have {missing}"),
          },
        ));
      }
    }
  }

  /// Lists the lines of a definition: its header, and its fields, which a patch may write in another file.
  pub(crate) fn list_lines(entry: &DefinitionEntry) -> impl Iterator<Item = &DefinitionLocation> {
    std::iter::once(entry.get_location()).chain(entry.list_fields().map(|(_, field)| &field.location))
  }

  /// Reports bones in the masks of the rig `key` that the rig does not list.
  fn check_mask_bones(
    key: &DefinitionKey,
    entry: &DefinitionEntry,
    scope: &DefinitionScope<'_>,
    findings: &mut Vec<Finding>,
  ) {
    for (mask, field) in entry
      .list_under("masks")
      .filter(|(_, it)| scope.covers(key, &it.location.file))
    {
      let missing: Vec<String> = field
        .value
        .to_items()
        .iter()
        .flat_map(|it| it.iter())
        .map(ToString::to_string)
        .filter(|it| !entry.holds(&format!("bones.{it}")))
        .collect();

      if !missing.is_empty() {
        findings.push(Self::locate(
          ModelRule::MissingBone,
          &field.location,
          format!("[{key}] masks.{mask}: the rig lists no bones {}", NameList(&missing)),
        ));
      }
    }
  }
}
