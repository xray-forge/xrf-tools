use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer, DefinitionLocation,
  DefinitionNames, DefinitionSource, DefinitionTree, DefinitionTreeChecker, HeaderlessDefinitionReader,
};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::definition::sound_definition_fields::SoundDefinitionFields;
use crate::rule::sound_rule::SoundRule;
use crate::schema::sound_schemas::SoundSchemas;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;
use crate::settings::sound_settings_table::SoundSettingsTable;
use crate::sound::sound_definition::SoundDefinition;

/// Definitions of a game's sounds, read from its files.
#[derive(Clone, Debug)]
pub struct SoundDefinitions {
  /// Sounds by the names that other definitions use.
  pub sounds: BTreeMap<String, SoundDefinition>,
  /// Settings of the sounds named by path.
  pub table: SoundSettingsTable,
  schemas: LtxSchemaSet,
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
    let schemas: LtxSchemaSet = SoundSchemas::create();
    let mut found: DefinitionIssues = DefinitionIssues::default();
    let mut tree: DefinitionTree = DefinitionTree::read(layers, &DefinitionKindParts::from(&schemas), &mut found);

    DefinitionTreeChecker::check(&mut tree, &schemas, &mut found);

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

      if let Some(sound) = (SoundDefinitionFields { entry }).read_sound(&key, &presets, &mut found) {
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

      if let Some(scope) = fields.read_scope(&key, &mut found) {
        rules.push(SoundRule {
          name: key.name,
          scope,
          settings: fields.read_settings(),
        });
      }
    }

    let names: DefinitionNames = tree.collect_names();
    let is_refused: bool = found.count_failures() > 0;

    found.sort();
    issues.append(found);

    // The check of the tree has found every preset that a rule names.
    match SoundSettingsTable::new(presets, rules) {
      Ok(table) if !is_refused => Self {
        sounds,
        table,
        schemas,
        names,
      },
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

  /// Returns the path of the file beside `sound`, whether there is one or not.
  pub fn format_sidecar_path(sound: &str) -> String {
    format!("sounds\\{sound}.{}", XrayExtension::Ltx)
  }

  /// Returns the settings of the sound at the path `sound` in the tree of `search`.
  ///
  /// The file beside the sound has the last word. The rules set the rest, or `read_own` when there are none: the
  /// settings that the recording itself holds. Every problem of the file beside the sound is added to
  /// `issues`, and one that is refused or cannot be read sets nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path, or `read_own` fails.
  pub fn resolve(
    &self,
    search: &XraySearch,
    sound: &str,
    issues: &mut DefinitionIssues,
    read_own: impl FnOnce() -> XrfResult<SoundSettings>,
  ) -> XrfResult<SoundSettings> {
    let beside: Option<SoundSettingsOverride> = search
      .find(&Self::format_sidecar_path(sound))?
      .and_then(|asset| match Self::read_source(search, &asset) {
        Ok(source) => self.read_sidecar(&source, issues),
        Err(error) => {
          let location: DefinitionLocation = DefinitionLocation {
            file: Arc::from(asset.get_logical_path().as_str()),
            line: 1,
          };

          issues.push(DefinitionIssue::of_file(location, format!("cannot be read: {error}")));

          None
        }
      })
      // Files with a failure give no preset, though the file beside the sound may name one of theirs.
      .filter(|beside| {
        beside
          .preset
          .as_deref()
          .is_none_or(|preset| self.table.has_preset(preset))
      });

    // A preset is complete, so nothing of the recording's own is left to look at.
    if self.has_rules() || beside.as_ref().is_some_and(|it| it.preset.is_some()) {
      self.table.resolve(sound, beside.as_ref())
    } else {
      let own: SoundSettings = read_own()?;

      Ok(beside.map_or(own, |it| it.apply_to(&own)))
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

  /// Reads `source`, the file beside a sound. Every problem is added to `issues`; `None` when one of them is a failure.
  pub fn read_sidecar(
    &self,
    source: &DefinitionSource,
    issues: &mut DefinitionIssues,
  ) -> Option<SoundSettingsOverride> {
    let entry = HeaderlessDefinitionReader {
      schemas: &self.schemas,
      schema: self.schemas.get(SoundSchemas::SIDECAR)?,
      names: &self.names,
    }
    .read(source, issues)?;

    Some(SoundDefinitionFields { entry: &entry }.read_settings())
  }
}

/// Declares nothing.
impl Default for SoundDefinitions {
  fn default() -> Self {
    Self {
      sounds: BTreeMap::new(),
      table: SoundSettingsTable::default(),
      schemas: SoundSchemas::create(),
      names: DefinitionNames::default(),
    }
  }
}
