use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_sound_definition::{SoundDefinitionWriter, SoundDefinitions, SoundRule, SoundSettings};

use crate::sound_rule_builder::SoundRuleBuilder;
use crate::sound_settings_check::SoundSettingsCheck;

/// Definition files that give each sound of a tree its settings.
#[derive(Clone, Debug)]
pub struct ImportedSoundDefinitions {
  /// Texts of the files by their paths under the root of the tree.
  pub files: BTreeMap<String, String>,
  /// Number of rules in all files.
  pub rules: usize,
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
    let mut rules: BTreeMap<String, Vec<SoundRule>> = BTreeMap::new();

    for (top, own) in SoundRuleBuilder::build(sounds)? {
      // A directory may have the name of the file for the sounds in none.
      rules.entry(Self::name_file(&top)).or_default().extend(own);
    }

    let files: BTreeMap<String, String> = rules
      .iter()
      .map(|(path, rules)| (path.clone(), SoundDefinitionWriter::write(&BTreeMap::new(), rules)))
      .collect();

    SoundSettingsCheck::check(sounds, &Self::read(&files)?.table)?;

    Ok(Self {
      files,
      rules: rules.values().map(Vec::len).sum(),
    })
  }

  /// Returns the path of the file for `top`, a directory right under `sounds` or empty.
  fn name_file(top: &str) -> String {
    let name: &str = if top.is_empty() { Self::ROOT_NAME } else { top };

    format!("{}\\{name}.ltx", SoundDefinitions::DIRECTORY)
  }

  /// Reads `files` as a game does.
  ///
  /// # Errors
  ///
  /// Returns an error with the first problem in them.
  fn read(files: &BTreeMap<String, String>) -> XrfResult<SoundDefinitions> {
    let layer: DefinitionLayer = DefinitionLayer {
      files: files
        .iter()
        .map(|(path, text)| DefinitionSource {
          path: path.clone(),
          bytes: text.clone().into_bytes(),
        })
        .collect(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    SoundDefinitions::read(&[layer], &mut issues).ok_or_else(|| {
      XrfError::invalid(format!(
        "The rules of the sounds do not read: {}",
        issues.iter().next().map(ToString::to_string).unwrap_or_default()
      ))
    })
  }
}
