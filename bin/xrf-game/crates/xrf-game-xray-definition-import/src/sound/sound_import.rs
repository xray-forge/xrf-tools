use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_sound_definition::SoundSettings;
use xrf_sound_xray_import::ImportedSoundDefinitions;

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::sound::named_sound::NamedSound;
use crate::sound::xray_sound_file::XraySoundFile;

/// Import of the settings that X-Ray keeps in the sounds, as presets and rules.
pub(crate) struct SoundImport;

impl SoundImport {
  /// Directory under a tree's `definitions` of the files for sounds.
  pub(crate) const DIRECTORY: &'static str = "sounds";

  /// Returns whether the file at `path` is one for sounds, which the game reads apart from the others.
  pub(crate) fn has_file(path: &str) -> bool {
    path
      .split_once('/')
      .is_some_and(|(directory, _)| directory == Self::DIRECTORY)
  }

  /// Returns the files that give each of `sounds` its settings. One that does not read is noted and has no rule made
  /// for it.
  ///
  /// # Errors
  ///
  /// Returns an error when the files would give a sound other settings than its own.
  pub(crate) fn read_all(
    sounds: &[XraySoundFile],
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut settings: BTreeMap<String, SoundSettings> = BTreeMap::new();
    let mut game_types: BTreeMap<&str, usize> = BTreeMap::new();

    for XraySoundFile { path, sound } in sounds {
      match sound {
        Ok(NamedSound { name, imported }) => {
          if imported.is_default {
            notes.push(DefinitionImportNote::of_section(
              path,
              "has no settings of its own, so it has the defaults",
            ));
          }

          if let Some(game_type) = &imported.game_type {
            *game_types.entry(game_type).or_default() += 1;
          }

          settings.insert(name.clone(), imported.settings);
        }
        Err(error) => notes.push(DefinitionImportNote::of_section(
          path,
          &format!("gives no settings: {error}"),
        )),
      }
    }

    if !game_types.is_empty() {
      let game_types: Vec<String> = game_types
        .iter()
        .map(|(game_type, count)| format!("{game_type} {count}"))
        .collect();

      notes.push(DefinitionImportNote::of_section(
        Self::DIRECTORY,
        &format!("types for the AI are not kept: {}", game_types.join(", ")),
      ));
    }

    Ok(
      ImportedSoundDefinitions::create(&settings)?
        .files
        .into_iter()
        .map(|(path, file)| DefinitionImportFile {
          path: format!(
            "{}/{}",
            Self::DIRECTORY,
            path.rsplit('\\').next().unwrap_or(path.as_str())
          ),
          text: file.text,
          definitions: file.presets + file.rules,
        })
        .collect(),
    )
  }
}
