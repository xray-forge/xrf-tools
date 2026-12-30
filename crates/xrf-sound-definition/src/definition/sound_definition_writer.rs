use std::fmt::{Display, Write};

use xrf_collections::BTreeMap;

use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule::SoundRule;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;

/// Writer of the definitions of sounds, whose numbers read back exactly. Its lines end with LF.
///
/// It checks nothing: [`SoundDefinitions`](crate::SoundDefinitions) refuses what is wrong when it reads the text.
#[derive(Debug, Default)]
pub struct SoundDefinitionWriter {
  text: String,
}

impl SoundDefinitionWriter {
  /// Characters besides letters and digits that a path holds without quotes.
  const PLAIN: [char; 7] = [' ', '_', '-', '.', '\\', '$', '*'];

  /// Writes a file of `presets`, each with all of its settings, and then `rules`.
  pub fn write(presets: &BTreeMap<String, SoundSettings>, rules: &[SoundRule]) -> String {
    let mut writer: Self = Self::default();

    for (name, preset) in presets {
      writer.push_header(SoundSettings::PRESET_KIND, name);
      writer.push_settings(&SoundSettingsOverride::from(preset));
    }

    for SoundRule { name, scope, settings } in rules {
      writer.push_header(SoundRule::KIND, name);

      match scope {
        SoundRuleScope::Directory(directory) => {
          writer.push_field("directory", Some(Self::format_path(directory.as_str())));
        }
        SoundRuleScope::Files(masks) => {
          let mut masks: Vec<&str> = masks.iter().map(SoundMask::as_str).collect();

          // A `;` after the first quoted text of a line opens a comment, unless that text has one too.
          masks.sort_by_key(|mask| !mask.contains(';'));

          let masks: Vec<String> = masks.into_iter().map(Self::format_path).collect();

          writer.push_field("files", Some(masks.join(", ")));
        }
      }

      writer.push_settings(settings);
    }

    writer.text
  }

  /// Writes the file beside a sound that sets `settings`.
  pub fn write_sidecar(settings: &SoundSettingsOverride) -> String {
    let mut writer: Self = Self::default();

    writer.push_settings(settings);

    writer.text
  }

  fn push_header(&mut self, kind: &str, name: &str) {
    if !self.text.is_empty() {
      self.text.push('\n');
    }

    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "[{kind}.{name}]");
  }

  /// Writes the settings that are set.
  fn push_settings(&mut self, settings: &SoundSettingsOverride) {
    let SoundSettingsOverride {
      preset,
      min_distance,
      max_distance,
      volume,
      noise_distance,
      is_occluded,
    } = settings;

    self.push_field("preset", preset.as_ref());
    self.push_field("min_distance", *min_distance);
    self.push_field("max_distance", *max_distance);
    self.push_field("volume", *volume);
    self.push_field("noise_distance", *noise_distance);
    self.push_field("is_occluded", *is_occluded);
  }

  /// Writes `value`, a number as the shortest text that reads back as the same one.
  fn push_field(&mut self, name: &str, value: Option<impl Display>) {
    if let Some(value) = value {
      let _ = writeln!(self.text, "{name} = {value}");
    }
  }

  /// Returns `path` as a field holds it, in quotes when a character of it could be syntax or a space at an end of it
  /// would be trimmed.
  fn format_path(path: &str) -> String {
    let is_plain: bool = path.chars().all(|it| it.is_alphanumeric() || Self::PLAIN.contains(&it));

    if is_plain && path.trim() == path {
      String::from(path)
    } else {
      format!("\"{path}\"")
    }
  }
}
