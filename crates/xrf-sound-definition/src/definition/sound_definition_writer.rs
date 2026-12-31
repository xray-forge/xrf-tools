use std::fmt::{Display, Write};

use xrf_collections::BTreeMap;

use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule::SoundRule;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;
use crate::sound::sound_definition::SoundDefinition;
use crate::sound::sound_layer::SoundLayer;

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
          writer.push_field("files", Some(Self::format_paths(masks.iter().map(SoundMask::as_str))));
        }
      }

      writer.push_settings(settings);
    }

    writer.text
  }

  /// Writes a file of `sounds`, each without the values that are the defaults, but for those of a layer with a name that
  /// would read back as the sound's own. The files of a layer may change their order, which means nothing.
  pub fn write_sounds(sounds: &BTreeMap<String, SoundDefinition>) -> String {
    let mut writer: Self = Self::default();
    let default: SoundSettings = SoundSettings::default();
    let default_layer: SoundLayer = SoundLayer::new(None, Vec::new(), &default);

    for (name, sound) in sounds {
      let SoundDefinition {
        layers,
        noise_distance,
        pitch_variation,
        volume_variation,
      } = sound;

      writer.push_header(SoundDefinition::KIND, name);

      let own: &SoundLayer = layers.iter().find(|it| it.name.is_none()).unwrap_or(&default_layer);

      for layer in layers {
        writer.push_layer(layer, own);
      }

      writer.push_field("noise_distance", Self::unless(*noise_distance, default.noise_distance));
      writer.push_field("pitch_variation", Self::unless(*pitch_variation, 0.0));
      writer.push_field("volume_variation", Self::unless(*volume_variation, 0.0));
    }

    writer.text
  }

  fn push_header(&mut self, kind: &str, name: &str) {
    if !self.text.is_empty() {
      self.text.push('\n');
    }

    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "[{kind}.{name}]");
  }

  /// Writes a layer: on a line of its own when it has a name, else as fields of the sound. One with a name takes what it
  /// leaves out from the sound's `own`, so it leaves out a default only where that has it too.
  fn push_layer(&mut self, layer: &SoundLayer, own: &SoundLayer) {
    let SoundLayer {
      name,
      files,
      min_distance,
      max_distance,
      volume,
      is_occluded,
    } = layer;
    let default: SoundSettings = SoundSettings::default();
    let files: String = Self::format_paths(files.iter().map(String::as_str));
    let settings: SoundSettingsOverride = SoundSettingsOverride {
      min_distance: Self::unless_both(*min_distance, own.min_distance, default.min_distance),
      max_distance: Self::unless_both(*max_distance, own.max_distance, default.max_distance),
      volume: Self::unless_both(*volume, own.volume, default.volume),
      is_occluded: Self::unless_both(*is_occluded, own.is_occluded, default.is_occluded),
      ..SoundSettingsOverride::default()
    };

    if let Some(name) = name {
      let mut fields: Self = Self::default();

      fields.push_field("files", Some(format!("[{files}]")));
      fields.push_settings(&settings);

      let fields: Vec<&str> = fields.text.lines().collect();

      self.push_field(&format!("layers.{name}"), Some(format!("{{ {} }}", fields.join(", "))));
    } else {
      self.push_field("files", Some(files));
      self.push_settings(&settings);
    }
  }

  /// Returns `value` unless it is the `default`, which is left out.
  fn unless<T: PartialEq>(value: T, default: T) -> Option<T> {
    (value != default).then_some(value)
  }

  /// Returns `value` unless it and `own` are the `default`, which is left out.
  fn unless_both<T: PartialEq>(value: T, own: T, default: T) -> Option<T> {
    (value != default || own != default).then_some(value)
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

  /// Returns `paths` as a list on one line.
  fn format_paths<'p>(paths: impl Iterator<Item = &'p str>) -> String {
    let mut paths: Vec<&str> = paths.collect();

    // A `;` after the first quoted text of a line opens a comment, unless that text has one too.
    paths.sort_by_key(|path| !path.contains(';'));

    let paths: Vec<String> = paths.into_iter().map(Self::format_path).collect();

    paths.join(", ")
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
