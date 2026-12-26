use std::path::{Path, PathBuf};
use std::str::FromStr;

use xrf_ltx::Ltx;

use crate::game_loaded_settings::GameLoadedSettings;
use crate::game_preset::GamePreset;
use crate::game_setting_override::GameSettingOverride;
use crate::game_settings::GameSettings;

/// Settings file contents: its base preset and its overrides.
#[derive(Debug, Default)]
pub(crate) struct GameSettingsFile {
  pub preset: Option<GamePreset>,
  pub overrides: Vec<GameSettingOverride>,
}

impl GameSettings {
  /// Section for the file's own choices rather than a settings group.
  pub(crate) const FILE_SECTION: &'static str = "settings";

  /// Key in [`Self::FILE_SECTION`] naming the base preset.
  pub(crate) const PRESET_KEY: &'static str = "preset";

  /// Loads a run's settings: a preset, then the settings file's values, then each `<path>=<value>` in `sets`.
  ///
  /// The preset is `preset` if given, else the file's, else the default. The first existing file in `files` is used; an
  /// unreadable one is logged and skipped.
  pub fn load(files: &[PathBuf], preset: Option<GamePreset>, sets: &[String]) -> GameLoadedSettings {
    let file: GameSettingsFile = files
      .iter()
      .find(|file| file.is_file())
      .map(|file| Self::read_settings_file(file))
      .unwrap_or_default();
    let preset: GamePreset = preset.or(file.preset).unwrap_or_default();
    let overrides: Vec<GameSettingOverride> = file
      .overrides
      .into_iter()
      .chain(sets.iter().filter_map(|argument| {
        let over: Option<GameSettingOverride> = GameSettingOverride::parse_argument(argument);

        if over.is_none() {
          log::warn!("Argument '--set {argument}' left out: write it as <path>=<value>");
        }

        over
      }))
      .collect();

    log::info!(
      "Settings start from the {preset:?} preset, {} changed over it",
      overrides.len()
    );

    GameLoadedSettings {
      preset,
      settings: preset.get_settings().merge(&overrides),
    }
  }

  /// Reads the settings file at `path`; an unreadable file is logged and gives an empty result.
  pub(crate) fn read_settings_file(path: &Path) -> GameSettingsFile {
    match Ltx::read_from_file_standard(path) {
      Ok(ltx) => {
        log::info!("Settings read from '{}'", path.display());

        Self::read_settings_ltx(&ltx, &path.display().to_string())
      }
      Err(error) => {
        log::warn!(
          "Settings file '{}' left out, it cannot be read: {error}",
          path.display()
        );

        GameSettingsFile::default()
      }
    }
  }

  /// Reads the settings from `ltx`, where a section names a group path (`[view.shadows.contact]`) and a key a setting.
  ///
  /// The section `[settings]` holds the file's preset.
  pub(crate) fn read_settings_ltx(ltx: &Ltx, origin: &str) -> GameSettingsFile {
    let mut file: GameSettingsFile = GameSettingsFile::default();

    for (section, fields) in ltx {
      for (key, value) in fields {
        if section.eq_ignore_ascii_case(Self::FILE_SECTION) {
          Self::read_file_choice(&mut file, key, value, origin);
        } else {
          file.overrides.push(GameSettingOverride {
            path: Self::format_field_path(section, key),
            value: value.trim().to_owned(),
            origin: origin.to_owned(),
          });
        }
      }
    }

    file
  }

  /// Returns the path of the setting that field `key` in `section` sets, spelled as in the file.
  pub(crate) fn format_field_path(section: &str, key: &str) -> String {
    format!("{}.{}", section.trim(), key.trim())
  }

  fn read_file_choice(file: &mut GameSettingsFile, key: &str, value: &str, origin: &str) {
    if !key.trim().eq_ignore_ascii_case(Self::PRESET_KEY) {
      log::warn!(
        "Settings '[{}] {key}' ({origin}) left out: the file names no such choice",
        Self::FILE_SECTION
      );

      return;
    }

    match GamePreset::from_str(value) {
      Ok(preset) => file.preset = Some(preset),
      Err(reason) => log::warn!("Preset '{value}' ({origin}) left out: {reason}"),
    }
  }
}
