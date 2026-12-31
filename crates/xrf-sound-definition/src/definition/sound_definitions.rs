use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer, DefinitionNames, DefinitionSource,
  DefinitionTree,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::definition::sound_definition_fields::SoundDefinitionFields;
use crate::definition::sound_definition_tree::SoundDefinitionTree;
use crate::rule::sound_rule::SoundRule;
use crate::schema::sound_schemas::SoundSchemas;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;
use crate::settings::sound_settings_table::SoundSettingsTable;
use crate::sound::sound_definition::SoundDefinition;

/// Definitions of a game's sounds, read from its files.
#[derive(Clone, Debug, Default)]
pub struct SoundDefinitions {
  /// Sounds by the names that other definitions use.
  pub sounds: BTreeMap<String, SoundDefinition>,
  /// Settings of the sounds named by path.
  pub table: SoundSettingsTable,
  /// Names of the definitions, those that are refused among them.
  names: DefinitionNames,
}

impl SoundDefinitions {
  /// Directory of the definition files, under the root of a tree.
  pub const DIRECTORY: &'static str = "definitions\\sounds";

  /// Reads the bytes of every definition file under [`Self::DIRECTORY`], at any depth, as one layer; empty for a tree
  /// with none.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub fn read_layer(search: &XraySearch) -> XrfResult<DefinitionLayer> {
    let search: XraySearch = search.clone().with_prefix(Self::DIRECTORY)?;
    let files: Vec<XrfResult<DefinitionSource>> = search
      .list_files()
      .par_iter()
      .filter(|asset| asset.get_logical_path().has_extension(XrayExtension::Ltx))
      .map(|asset| Self::read_source(&search, asset))
      .collect();
    // In order, so that the first of several faults is the one returned.
    let files: Vec<DefinitionSource> = files.into_iter().collect::<XrfResult<_>>()?;

    Ok(DefinitionLayer { files })
  }

  /// Reads the files of `layers`, those under [`Self::DIRECTORY`], starting with the base game's. Every problem is
  /// added to `issues`. With a failure among them it declares nothing and keeps the names, by which the definitions
  /// that name sounds are checked.
  pub fn read(layers: &[DefinitionLayer], issues: &mut DefinitionIssues) -> Self {
    let SoundDefinitionTree {
      definitions,
      issues: found,
      ..
    } = SoundDefinitionTree::read(layers);

    issues.append(found);

    definitions
  }

  /// Reads what `tree` declares. `found` holds the issues of the tree, and takes those found here.
  pub(crate) fn read_from(tree: &DefinitionTree, found: &mut DefinitionIssues) -> Self {
    let presets: BTreeMap<String, SoundSettings> = tree
      .list_kind(SoundSettings::PRESET_KIND)
      .map(|(name, entry)| {
        let settings: SoundSettingsOverride = SoundDefinitionFields { entry }.read_settings();

        (String::from(name), settings.apply_to(&SoundSettings::default()))
      })
      .collect();
    let mut sounds: BTreeMap<String, SoundDefinition> = BTreeMap::new();

    for (name, entry) in tree.list_kind(SoundDefinition::KIND) {
      let key: DefinitionKey = Self::create_key(SoundDefinition::KIND, name);

      if let Some(sound) = (SoundDefinitionFields { entry }).read_sound(&key, &presets, found) {
        sounds.insert(key.name, sound);
      }
    }

    let mut rules: Vec<SoundRule> = Vec::new();

    for (name, entry) in tree.list_kind(SoundRule::KIND) {
      let fields: SoundDefinitionFields<'_> = SoundDefinitionFields { entry };
      let key: DefinitionKey = Self::create_key(SoundRule::KIND, name);

      // What the schema refuses is reported already, and reads as a rule for no sound.
      if ["directory", "files"].iter().any(|path| found.has_failure(&key, path)) {
        continue;
      }

      if let Some(scope) = fields.read_scope(&key, found) {
        rules.push(SoundRule {
          name: key.name,
          scope,
          settings: fields.read_settings(),
        });
      }
    }

    let names: DefinitionNames = tree.collect_names();
    let is_refused: bool = found.count_failures() > 0;

    // The check of the tree has found every preset that a rule names.
    match SoundSettingsTable::new(presets, rules) {
      Ok(table) if !is_refused => Self { sounds, table, names },
      _ => Self {
        names,
        ..Self::default()
      },
    }
  }

  /// Returns the names of the definitions, those that are refused among them.
  pub fn get_names(&self) -> &DefinitionNames {
    &self.names
  }

  /// Returns whether the files declare a rule.
  pub fn has_rules(&self) -> bool {
    self.table.count_rules() > 0
  }

  /// Returns whether `source`, one of the definition files, has a preset or a rule, which give the sounds named by path
  /// their settings. One that does not parse has none.
  pub fn has_settings(source: &DefinitionSource) -> bool {
    DefinitionTree::find_kinds(source, &DefinitionKindParts::from(&SoundSchemas::create())).is_some_and(|kinds| {
      [SoundSettings::PRESET_KIND, SoundRule::KIND]
        .iter()
        .any(|kind| kinds.contains(*kind))
    })
  }

  /// Returns the settings of the sound at the path `sound`: those of the rules, or from `read_own` when there are none,
  /// which reads what the recording itself holds.
  ///
  /// # Errors
  ///
  /// Returns an error when there are rules and `sound` is no path, or `read_own` fails.
  pub fn resolve(&self, sound: &str, read_own: impl FnOnce() -> XrfResult<SoundSettings>) -> XrfResult<SoundSettings> {
    if self.has_rules() {
      self.table.resolve(sound)
    } else {
      read_own()
    }
  }

  fn create_key(kind: &str, name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(kind),
      name: String::from(name),
    }
  }

  fn read_source(search: &XraySearch, asset: &XrayAsset) -> XrfResult<DefinitionSource> {
    // A file system notices an edit made by another program only in a file that it retains, so the text is retained.
    let text: Arc<Vec<u8>> = search.read_parsed(asset, Ok)?;

    Ok(DefinitionSource {
      path: String::from(asset.get_logical_path().as_str()),
      bytes: text.to_vec(),
    })
  }
}
