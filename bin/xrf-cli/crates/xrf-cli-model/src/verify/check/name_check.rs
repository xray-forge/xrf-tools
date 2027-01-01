use std::path::Path;

use xrf_collections::BTreeSet;
use xrf_definition::{DefinitionEntry, DefinitionKey, DefinitionTree};
use xrf_gltf::GltfFormat;
use xrf_model_definition::{ClipSetDefinition, ModelDefinition, RigDefinition};
use xrf_report::Finding;
use xrf_vfs::XraySearch;

use crate::verify::check::clip_set_players::ClipSetPlayers;
use crate::verify::check::mask_check::MaskCheck;
use crate::verify::check::name_list::NameList;
use crate::verify::check::rig_check::RigCheck;
use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rule::ModelRule;

/// Check of what definitions say of each other and of files, which no schema does.
pub(crate) struct NameCheck<'a> {
  pub(crate) search: &'a XraySearch,
  pub(crate) definitions: &'a ModelDefinitions,
  pub(crate) scope: &'a DefinitionScope<'a>,
}

impl NameCheck<'_> {
  /// Reports the names on lines of the scope that lead nowhere.
  pub(crate) fn check(&self, findings: &mut Vec<Finding>) {
    let tree: &DefinitionTree = self.definitions.get_tree();

    // What seems missing may be in a file that does not read.
    if !tree.is_complete() {
      self.report_unchecked(findings);

      return;
    }

    let players: ClipSetPlayers<'_> = ClipSetPlayers::new(tree);
    let mut masks: MaskCheck<'_> = MaskCheck::new(self.definitions, self.scope);

    for (name, entry) in tree.list_kind(ModelDefinition::KIND) {
      let key: DefinitionKey = DefinitionKey::new(ModelDefinition::KIND, name);

      self.check_source(&key, entry, findings);
      self.check_clip_sets(&key, entry, players.list_missing(name), findings);
    }

    for (name, entry) in tree.list_kind(ClipSetDefinition::KIND) {
      let key: DefinitionKey = DefinitionKey::new(ClipSetDefinition::KIND, name);

      self.check_source(&key, entry, findings);
      masks.check(&key, entry, players.list_models(name), findings);
    }

    for (name, entry) in tree.list_kind(RigDefinition::KIND) {
      RigCheck {
        key: &DefinitionKey::new(RigDefinition::KIND, name),
        entry,
        scope: self.scope,
      }
      .check(findings);
    }
  }

  /// Warns that files of the further roots keep names from being checked. One of the input's own tree is an issue of
  /// its own.
  fn report_unchecked(&self, findings: &mut Vec<Finding>) {
    let unread: BTreeSet<&str> = self.definitions.list_unparsed_elsewhere();

    if !unread.is_empty() {
      findings.push(ModelRule::UncheckedNames.report(format!(
        "what definitions say of each other was not checked, as these files do not read: {}",
        NameList(&unread.into_iter().map(String::from).collect::<Vec<String>>())
      )));
    }
  }

  /// Reports a source of the definition `key` that is not there or is no glTF file.
  fn check_source(&self, key: &DefinitionKey, entry: &DefinitionEntry, findings: &mut Vec<Finding>) {
    // The schema reports one that is not written.
    let Some(source) = entry.get_text("source") else {
      return;
    };

    if !self.scope.covers(key, &entry.locate("source").file) {
      return;
    }

    let fault: &str = if !matches!(self.search.find(source), Ok(Some(_))) {
      "there is no"
    } else if GltfFormat::find_by_path(Path::new(source)).is_none() {
      "it is no glTF file:"
    } else {
      return;
    };

    findings
      .push(ModelRule::MissingSource.report_at(entry.locate("source"), format!("[{key}] source: {fault} {source}")));
  }

  /// Reports the clip sets that the model `key` plays and that are `missing`.
  fn check_clip_sets(
    &self,
    key: &DefinitionKey,
    entry: &DefinitionEntry,
    missing: &[String],
    findings: &mut Vec<Finding>,
  ) {
    if !missing.is_empty() && self.scope.covers(key, &entry.locate("clip_sets").file) {
      findings.push(ModelRule::MissingClipSet.report_at(
        entry.locate("clip_sets"),
        format!("[{key}] clip_sets: nothing declares {}", NameList(missing)),
      ));
    }
  }
}
