use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer,
  DefinitionLocation, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_gltf::GltfFormat;
use xrf_ltx::{Ltx, LtxValue};
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, ModelSchemas, RigDefinition};
use xrf_model_xray_import::XrayModelImport;
use xrf_report::Finding;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Definitions of the models of a tree and of the roots below it, checked against their schemas.
pub(crate) struct ModelDefinitions {
  tree: DefinitionTree,
  issues: DefinitionIssues,
  /// Places of the definition files.
  files: Vec<String>,
  /// Those of [`Self::files`] that are where the game does not look.
  unread: Vec<String>,
}

impl ModelDefinitions {
  /// Reads the definitions that `search` finds as the game does, in one layer, where a file of a higher root hides one of
  /// its path below. Those under `tree` are named by their place in it, and the others by their whole path.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(tree: &Path, search: &XraySearch) -> XrfResult<Self> {
    let schemas: LtxSchemaSet = ModelSchemas::create();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut unread: Vec<String> = Vec::new();
    let mut layer: DefinitionLayer = DefinitionLayer { files: Vec::new() };

    for asset in search.list_files() {
      let place: &XrayLogicalPath = asset.get_logical_path();

      if !place.has_extension(XrayExtension::Ltx) {
        continue;
      }

      let bytes: Vec<u8> = search.read_asset(&asset)?;

      if !Self::is_definition_file(place, &bytes, search) {
        continue;
      }

      let path: String = Self::format_place(&asset, tree);

      if !matches!(place.strip_prefix(ModelSchemas::DIRECTORY), Ok(Some(_))) {
        unread.push(path.clone());
      }

      layer.files.push(DefinitionSource { path, bytes });
    }

    let files: Vec<String> = layer.files.iter().map(|it| it.path.clone()).collect();
    let mut definitions: DefinitionTree =
      DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

    DefinitionTreeChecker::check(&mut definitions, &schemas, &mut issues);
    issues.sort();

    Ok(Self {
      tree: definitions,
      issues,
      files,
      unread,
    })
  }

  /// Returns whether a definition file `is_wanted` by its place.
  pub(crate) fn has_file(&self, is_wanted: impl Fn(&str) -> bool) -> bool {
    self.files.iter().any(|it| is_wanted(it))
  }

  /// Reports the definition files that `is_wanted` by their place and that the game does not read.
  pub(crate) fn check_places(&self, is_wanted: impl Fn(&str) -> bool, findings: &mut Vec<Finding>) {
    findings.extend(self.unread.iter().filter(|it| is_wanted(it)).map(|it| {
      ModelRule::UnreadDefinition
        .report(format!(
          "the game reads the definitions of models under {} alone",
          ModelSchemas::DIRECTORY
        ))
        .with_subject(Some(it.clone()))
    }));
  }

  /// Returns the issues that the schemas find in the files that `is_wanted` by their place.
  pub(crate) fn list_issues(&self, is_wanted: impl Fn(&str) -> bool) -> impl Iterator<Item = &DefinitionIssue> {
    self.issues.iter().filter(move |it| is_wanted(&it.location.file))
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

  /// Checks what lines in the files that `is_wanted` by their place say of other definitions, which no schema does.
  pub(crate) fn check_names(&self, search: &XraySearch, is_wanted: impl Fn(&str) -> bool, findings: &mut Vec<Finding>) {
    // What seems missing may be in a file that does not read.
    if !self.tree.is_complete() {
      let unread: BTreeSet<String> = self
        .issues
        .iter()
        .filter(|it| it.key.is_none() && !is_wanted(&it.location.file))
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

    for (name, entry) in self.tree.list_kind(ModelDefinition::KIND) {
      if is_wanted(&entry.locate("source").file) {
        Self::check_source(search, ModelDefinition::KIND, name, entry, findings);
      }

      if is_wanted(&entry.locate("clip_sets").file) {
        self.check_played(name, entry, findings);
      }
    }

    for (name, entry) in self.tree.list_kind(ClipSetDefinition::KIND) {
      if is_wanted(&entry.locate("source").file) {
        Self::check_source(search, ClipSetDefinition::KIND, name, entry, findings);
      }

      self.check_masks(name, entry, &is_wanted, findings);
    }

    for (name, entry) in self.tree.list_kind(RigDefinition::KIND) {
      Self::check_mask_bones(name, entry, &is_wanted, findings);
    }
  }

  /// Returns whether an `.ltx` has definitions. One beside a glTF file is meant to, whatever its headers are, unless it is
  /// X-Ray's list of the partitions of a model.
  fn is_definition_file(place: &XrayLogicalPath, bytes: &[u8], search: &XraySearch) -> bool {
    ModelSchemas::is_definition_file(bytes)
      || (Self::is_beside_model(place, search)
        && !Ltx::read_from_str(&String::from_utf8_lossy(bytes)).is_ok_and(|it| XrayModelImport::is_partition_file(&it)))
  }

  fn is_beside_model(place: &XrayLogicalPath, search: &XraySearch) -> bool {
    place.as_str().rsplit_once('.').is_some_and(|(stem, _)| {
      GltfFormat::ALL
        .iter()
        .any(|it| matches!(search.find(&format!("{stem}.{}", it.get_extension())), Ok(Some(_))))
    })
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
    self.tree.list_kind(kind).filter(move |(_, entry)| {
      entry
        .get_text("source")
        .and_then(|it| XrayLogicalPath::new(it).ok())
        .is_some_and(|it| it == *place)
    })
  }

  fn find_rig<'a>(&'a self, model: &'a DefinitionEntry) -> Option<(&'a str, &'a DefinitionEntry)> {
    let name: &str = model.get_text("rig")?;

    let key: DefinitionKey = DefinitionKey {
      kind: String::from(RigDefinition::KIND),
      name: String::from(name),
    };

    Some((name, self.tree.get(&key)?))
  }

  /// Returns the clip sets that a model names, in order.
  fn list_played(model: &DefinitionEntry) -> Vec<String> {
    model
      .get_field("clip_sets")
      .and_then(|it| it.value.to_items().ok().map(|it| it.into_owned()))
      .into_iter()
      .flatten()
      .filter_map(|it| match it {
        LtxValue::Text(text) => LtxValue::unquote_text(&text).ok().map(String::from),
        LtxValue::List(_) | LtxValue::Record(_) => None,
      })
      .collect()
  }

  /// Returns whether `name` in the clip sets of a model stands for the set `set`.
  fn stands_for(name: &str, set: &str) -> bool {
    set
      .strip_prefix(name)
      .is_some_and(|it| it.is_empty() || it.starts_with('.'))
  }

  /// Creates the finding that the line at `location` breaks a rule.
  pub(crate) fn locate(rule: ModelRule, location: &DefinitionLocation, message: String) -> Finding {
    rule.report(message).with_subject(Some(location.to_string()))
  }

  fn check_source(search: &XraySearch, kind: &str, name: &str, entry: &DefinitionEntry, findings: &mut Vec<Finding>) {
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
      format!("[{kind}.{name}] source: {fault} {source}"),
    ));
  }

  /// Reports clip sets that a model plays and nothing declares.
  fn check_played(&self, name: &str, entry: &DefinitionEntry, findings: &mut Vec<Finding>) {
    let missing: Vec<String> = Self::list_played(entry)
      .into_iter()
      .filter(|played| {
        !self
          .tree
          .list_kind(ClipSetDefinition::KIND)
          .any(|(set, _)| Self::stands_for(played, set))
      })
      .collect();

    if !missing.is_empty() {
      findings.push(Self::locate(
        ModelRule::MissingClipSet,
        entry.locate("clip_sets"),
        format!(
          "[{}.{name}] clip_sets: nothing declares {}",
          ModelDefinition::KIND,
          NameList(&missing)
        ),
      ));
    }
  }

  /// Reports masks of a clip set that the rig of a model playing it does not have, when a line of any of the three
  /// `is_wanted`.
  fn check_masks(
    &self,
    name: &str,
    entry: &DefinitionEntry,
    is_wanted: &impl Fn(&str) -> bool,
    findings: &mut Vec<Finding>,
  ) {
    let masks: BTreeSet<&str> = ClipSetUse::new(name, entry).collect_field("mask");

    if masks.is_empty() {
      return;
    }

    let mut checked: BTreeSet<&str> = BTreeSet::new();

    for (_, model) in self.tree.list_kind(ModelDefinition::KIND) {
      if !Self::list_played(model).iter().any(|it| Self::stands_for(it, name)) {
        continue;
      }

      let Some((rig, definition)) = self.find_rig(model).filter(|(rig, _)| !checked.contains(rig)) else {
        continue;
      };
      let Some(location) = [entry, model, definition]
        .into_iter()
        .find_map(|it| Self::find_line(it, is_wanted))
      else {
        continue;
      };

      checked.insert(rig);

      let missing: Vec<String> = masks
        .iter()
        .filter(|it| !definition.holds(&format!("masks.{it}")))
        .map(|it| String::from(*it))
        .collect();

      if !missing.is_empty() {
        findings.push(Self::locate(
          ModelRule::MissingMask,
          location,
          format!(
            "[{}.{name}] mask: the rig {rig} of a model that plays it has no {}",
            ClipSetDefinition::KIND,
            NameList(&missing)
          ),
        ));
      }
    }
  }

  /// Finds the first line of a definition in a file that `is_wanted`: its header, or a field that a patch wrote.
  fn find_line<'a>(entry: &'a DefinitionEntry, is_wanted: &impl Fn(&str) -> bool) -> Option<&'a DefinitionLocation> {
    std::iter::once(entry.get_location())
      .chain(entry.list_fields().map(|(_, field)| &field.location))
      .find(|it| is_wanted(&it.file))
  }

  /// Reports bones of a rig's masks that the rig does not list.
  fn check_mask_bones(
    name: &str,
    entry: &DefinitionEntry,
    is_wanted: &impl Fn(&str) -> bool,
    findings: &mut Vec<Finding>,
  ) {
    for (mask, field) in entry.list_under("masks").filter(|(_, it)| is_wanted(&it.location.file)) {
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
          format!(
            "[{}.{name}] masks.{mask}: the rig lists no bones {}",
            RigDefinition::KIND,
            NameList(&missing)
          ),
        ));
      }
    }
  }
}
