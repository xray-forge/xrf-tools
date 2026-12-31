use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::Ltx;
use xrf_sound_definition::{SoundDefinitionWriter, SoundDefinitions, SoundSettings};

use crate::imported_sound_file::ImportedSoundFile;
use crate::rules::sound_rule_builder::SoundRuleBuilder;
use crate::rules::sound_rule_group::SoundRuleGroup;
use crate::rules::sound_settings_check::SoundSettingsCheck;

/// Definition files that give each sound of a tree its settings.
#[derive(Clone, Debug, Default)]
pub struct ImportedSoundDefinitions {
  /// Files by their paths under the root of the tree.
  pub files: BTreeMap<String, ImportedSoundFile>,
}

impl ImportedSoundDefinitions {
  /// Name of the file for the sounds that are in no directory.
  const ROOT_NAME: &'static str = "sounds";

  /// Creates the files for `sounds`, the settings of every sound by its name, one file for each directory right under
  /// `sounds`. They are read again, and every sound is looked up in them.
  ///
  /// # Errors
  ///
  /// Returns an error when the files do not read, or give a sound other settings than its own.
  pub fn create(sounds: &BTreeMap<String, SoundSettings>) -> XrfResult<Self> {
    let mut groups: BTreeMap<String, SoundRuleGroup> = BTreeMap::new();

    for (directory, SoundRuleGroup { presets, rules }) in SoundRuleBuilder::build(sounds)? {
      // A directory may have the name of the file for the sounds in none.
      let group: &mut SoundRuleGroup = groups.entry(Self::name_file(&directory)).or_default();

      group.presets.extend(presets);
      group.rules.extend(rules);
    }

    let definitions: Self = Self {
      files: groups
        .into_iter()
        .map(|(path, SoundRuleGroup { presets, rules })| {
          let file: ImportedSoundFile = ImportedSoundFile {
            text: Ltx::format_from_str(&SoundDefinitionWriter::write(&presets, &rules))?,
            presets: presets.len(),
            rules: rules.len(),
          };

          Ok((path, file))
        })
        .collect::<XrfResult<_>>()?,
    };

    SoundSettingsCheck::check(sounds, &definitions.read()?.table)?;

    Ok(definitions)
  }

  /// Returns the path of the file for `directory`, one right under `sounds` or empty.
  fn name_file(directory: &str) -> String {
    let name: &str = if directory.is_empty() {
      Self::ROOT_NAME
    } else {
      directory
    };

    format!("{}\\{name}.ltx", SoundDefinitions::DIRECTORY)
  }

  /// Reads the files as a game does.
  ///
  /// # Errors
  ///
  /// Returns an error with the first problem in them.
  fn read(&self) -> XrfResult<SoundDefinitions> {
    let layer: DefinitionLayer = DefinitionLayer {
      files: self
        .files
        .iter()
        .map(|(path, file)| DefinitionSource {
          path: path.clone(),
          bytes: file.text.clone().into_bytes(),
        })
        .collect(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    let definitions: SoundDefinitions = SoundDefinitions::read(&[layer], &mut issues);

    match issues.list_failures().next() {
      Some(failure) => Err(XrfError::invalid(format!(
        "The rules of the sounds do not read: {failure}"
      ))),
      None => Ok(definitions),
    }
  }
}
