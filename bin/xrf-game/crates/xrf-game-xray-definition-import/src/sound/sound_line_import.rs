use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::sound::played_sound_layer::PlayedSoundLayer;
use crate::sound::sound_definition_import::SoundDefinitionImport;

/// Import of the sound lines of a section that X-Ray plays in layers and by a type of its own, read as
/// `HUD_SOUND_COLLECTION_LAYERED::LoadSound` does.
///
/// A line naming a section takes its layers from that section's `snd_1_layer`, `snd_2_layer` and so on. Any other line
/// is a single layer. The sounds of a layer are at its key, then at the key followed by 1, 2 and so on.
pub(crate) struct SoundLineImport<'a> {
  /// Name of the section.
  pub(crate) name: &'a str,
  pub(crate) section: ConfigSection<'a>,
  pub(crate) config: &'a ConfigReader<'a>,
}

impl SoundLineImport<'_> {
  /// Adds the sound of line `key` to `sounds` and returns its name, `None` for a line without a recording.
  pub(crate) fn add(
    &self,
    key: &str,
    sounds: &mut SoundDefinitionImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Option<String> {
    let mut layers: Vec<PlayedSoundLayer<'_>> = Vec::new();

    for layer in self.read_layers(key) {
      let volume: f32 = layer.first().map_or(1.0, |(_, volume)| *volume);

      if layer.iter().any(|(_, other)| *other != volume) {
        notes.push(DefinitionImportNote::of_key(
          self.name,
          key,
          format!("plays one layer's sounds at different volumes, so all are written at {volume}"),
        ));
      }

      layers.push(PlayedSoundLayer {
        files: layer.into_iter().map(|(file, _)| file).collect(),
        volume,
        is_typed: true,
      });
    }

    sounds.add(self.name, key, &layers, notes)
  }

  /// Returns the non-empty layers of line `key`, each a list of sounds with their volumes.
  fn read_layers(&self, key: &str) -> Vec<Vec<(&str, f32)>> {
    let Some(line) = self.section.get(key) else {
      return Vec::new();
    };
    let layers: Vec<Vec<(&str, f32)>> = match self.config.find(Self::get_item(line, 0).unwrap_or_default()) {
      Some(layered) => (1..)
        .map(|layer: usize| format!("snd_{layer}_layer"))
        .map_while(|layer| layered.get(&layer).is_some().then(|| Self::read_layer(layered, &layer)))
        .collect(),
      None => vec![Self::read_layer(self.section, key)],
    };

    layers.into_iter().filter(|layer| !layer.is_empty()).collect()
  }

  /// Reads `key` and the numbered keys after it until one is missing, skipping lines that name no sound.
  fn read_layer<'a>(section: ConfigSection<'a>, key: &str) -> Vec<(&'a str, f32)> {
    let mut line: Option<&str> = section.get(key);
    let mut sounds: Vec<(&str, f32)> = Vec::new();

    for index in 1.. {
      let Some(sound) = line else {
        break;
      };

      if let Some(file) = Self::get_item(sound, 0).filter(|file| !file.is_empty()) {
        let volume: Option<f32> = Self::get_item(sound, 1).and_then(|volume| volume.parse().ok());

        sounds.push((file, volume.unwrap_or(1.0)));
      }

      line = section.get(&format!("{key}{index}"));
    }

    sounds
  }

  /// Returns the trimmed item `index` of the comma-separated `line`.
  fn get_item(line: &str, index: usize) -> Option<&str> {
    line.split(',').nth(index).map(str::trim)
  }
}
