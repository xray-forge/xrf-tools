use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer, DefinitionNames, DefinitionSource,
  DefinitionTree, DefinitionTreeChecker, HeaderlessDefinitionReader,
};
use xrf_ltx_schema::LtxSchemaSet;

use crate::definition::sound_definition_fields::SoundDefinitionFields;
use crate::rule::sound_rule::SoundRule;
use crate::schema::sound_schemas::SoundSchemas;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;
use crate::settings::sound_settings_table::SoundSettingsTable;

/// Presets and rules of a game's sounds, read from its definition files.
#[derive(Clone, Debug)]
pub struct SoundDefinitions {
  pub table: SoundSettingsTable,
  schemas: LtxSchemaSet,
  /// Names that the file beside a sound may use.
  names: DefinitionNames,
}

impl SoundDefinitions {
  /// Directory of the definition files, under the root of a tree.
  pub const DIRECTORY: &'static str = "definitions\\sounds";

  /// Reads the files of `layers`, those under [`Self::DIRECTORY`], starting with the base game's. Every problem is added
  /// to `issues`; `None` when one of them is a failure.
  pub fn read(layers: &[DefinitionLayer], issues: &mut DefinitionIssues) -> Option<Self> {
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
    let mut rules: Vec<SoundRule> = Vec::new();

    for (name, entry) in tree.list_kind(SoundRule::KIND) {
      let fields: SoundDefinitionFields<'_> = SoundDefinitionFields { entry };
      let key: DefinitionKey = DefinitionKey {
        kind: String::from(SoundRule::KIND),
        name: String::from(name),
      };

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

    let is_refused: bool = found.count_failures() > 0;

    found.sort();
    issues.append(found);

    if is_refused {
      return None;
    }

    Some(Self {
      // The check of the tree has found every preset that a rule names.
      table: SoundSettingsTable::new(presets, rules).ok()?,
      schemas,
      names: tree.collect_names(),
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
