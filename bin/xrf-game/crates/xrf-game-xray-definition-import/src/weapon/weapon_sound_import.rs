use xrf_game_definition::DefinitionWriter;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::sound::played_sound_layer::PlayedSoundLayer;
use crate::sound::sound_definition_import::SoundDefinitionImport;

/// Import of a firearm section's sound lines, read as `HUD_SOUND_COLLECTION_LAYERED::LoadSound` does.
///
/// A line naming a section takes its layers from that section's `snd_1_layer`, `snd_2_layer` and so on. Any other line
/// is a single layer. The sounds of a layer are at its key, then at the key followed by 1, 2 and so on.
pub(crate) struct WeaponSoundImport<'a> {
  /// Name of the firearm section.
  pub(crate) name: &'a str,
  pub(crate) section: ConfigSection<'a>,
  pub(crate) config: &'a ConfigReader<'a>,
  /// Whether the firearm takes a silencer or has one built in.
  pub(crate) is_suppressible: bool,
  /// Whether X-Ray plays its reloads by `snd_reload` and `snd_reload_1` alone (`CWeaponBM16::PlayReloadSound`).
  pub(crate) is_double_barrel: bool,
}

impl WeaponSoundImport<'_> {
  /// Key of the sound of a suppressed shot, as X-Ray spells it.
  pub(crate) const SUPPRESSED_SHOT: &'static str = "snd_silncer_shot";

  /// Keys of the reloads that a double barrel never plays.
  const UNPLAYED_BY_BARRELS: [&'static str; 5] = [
    "snd_reload_empty",
    "snd_reload_misfire",
    "snd_reload_actor",
    "snd_reload_empty_actor",
    "snd_reload_misfire_actor",
  ];

  /// Field of each event and the key it is read from.
  const EVENTS: [(&'static str, &'static str); 26] = [
    ("draw", "snd_draw"),
    ("holster", "snd_holster"),
    ("shot", "snd_shoot"),
    ("suppressed_shot", Self::SUPPRESSED_SHOT),
    ("misfired_shot", "snd_shot_misfire"),
    ("empty_click", "snd_empty"),
    ("jammed_click", "snd_misfire"),
    ("reload", "snd_reload"),
    ("reload_empty", "snd_reload_empty"),
    ("reload_jammed", "snd_reload_misfire"),
    ("reload_one", "snd_reload_1"),
    ("switch_mode", "snd_switch_mode"),
    ("open", "snd_open_weapon"),
    ("add_cartridge", "snd_add_cartridge"),
    ("close", "snd_close_weapon"),
    ("close_empty", "snd_close_weapon_empty"),
    ("player.draw", "snd_draw_actor"),
    ("player.holster", "snd_holster_actor"),
    ("player.first_shot", "snd_shoot_actor_first"),
    ("player.shot", "snd_shoot_actor"),
    ("player.misfired_shot", "snd_shot_misfire_actor"),
    ("player.empty_click", "snd_empty_actor"),
    ("player.jammed_click", "snd_misfire_actor"),
    ("player.reload", "snd_reload_actor"),
    ("player.reload_empty", "snd_reload_empty_actor"),
    ("player.reload_jammed", "snd_reload_misfire_actor"),
  ];

  /// Writes the firearm's `sounds` and adds each to `sounds`, leaving out events without any. The sound of a
  /// suppressed shot counts only where a silencer fits (`CWeaponMagazined::Load`).
  pub(crate) fn write(
    &self,
    weapon: &mut DefinitionWriter,
    sounds: &mut SoundDefinitionImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    weapon.start_part("sounds");

    for (event, key) in Self::EVENTS {
      if (key == Self::SUPPRESSED_SHOT && !self.is_suppressible)
        || (self.is_double_barrel && Self::UNPLAYED_BY_BARRELS.contains(&key))
      {
        continue;
      }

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
        });
      }

      if let Some(sound) = sounds.add(self.name, key, &layers, notes) {
        weapon.write(event, sound);
      }
    }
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
