use xrf_ltx::{Ltx, Section};

use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// The sound lines of one firearm section being read, as `HUD_SOUND_COLLECTION_LAYERED::LoadSound` reads them: a line
/// naming a section takes that section's `snd_1_layer`, `snd_2_layer` and on as its layers, and any other is its one
/// layer. A layer's sounds are its key, then the key followed by 1, 2 and on.
pub(crate) struct WeaponSoundImport<'a> {
  /// The firearm section's name.
  pub(crate) name: &'a str,
  pub(crate) section: &'a Section,
  pub(crate) system: &'a Ltx,
}

impl WeaponSoundImport<'_> {
  /// Each event's field and the key it is read from.
  const EVENTS: [(&'static str, &'static str); 25] = [
    ("draw", "snd_draw"),
    ("holster", "snd_holster"),
    ("shot", "snd_shoot"),
    ("misfired_shot", "snd_shot_misfire"),
    ("empty_click", "snd_empty"),
    ("jammed_click", "snd_misfire"),
    ("reload", "snd_reload"),
    ("reload_empty", "snd_reload_empty"),
    ("reload_jammed", "snd_reload_misfire"),
    ("reload_1", "snd_reload_1"),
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

  /// Writes the firearm's `sounds`; nothing where it has none.
  pub(crate) fn write(&self, text: &mut DefinitionText, notes: &mut Vec<DefinitionImportNote>) {
    let mut is_started: bool = false;

    for (event, key) in Self::EVENTS {
      for (index, layer) in self.read_layers(key).into_iter().enumerate() {
        let field: String = format!("{event}.{}", index + 1);
        let volume: f32 = layer.first().map_or(1.0, |(_, volume)| *volume);

        if !is_started {
          text.push_part(&format!("weapon.{}.sounds", DefinitionText::get_name(self.name)));
          is_started = true;
        }

        if layer.iter().any(|(_, other)| *other != volume) {
          notes.push(DefinitionImportNote {
            section: String::from(self.name),
            key: Some(String::from(key)),
            message: format!("plays one layer's sounds at different volumes, so all are written at {volume}"),
          });
        }

        let files: Vec<&str> = layer.into_iter().map(|(file, _)| file).collect();

        text.push_field(&format!("{field}.files"), files.join(", "));

        if volume != 1.0 {
          text.push_field(&format!("{field}.volume"), volume);
        }
      }
    }
  }

  /// Returns the layers of line `key`, each a list of sounds and their volumes; none empty.
  fn read_layers(&self, key: &str) -> Vec<Vec<(&str, f32)>> {
    let Some(line) = self.section.get(key) else {
      return Vec::new();
    };
    let layers: Vec<Vec<(&str, f32)>> = match self.system.section(Self::get_item(line, 0).unwrap_or_default()) {
      Some(layered) => (1..)
        .map(|layer: usize| format!("snd_{layer}_layer"))
        .map_while(|layer| layered.get(&layer).is_some().then(|| Self::read_layer(layered, &layer)))
        .collect(),
      None => vec![Self::read_layer(self.section, key)],
    };

    layers.into_iter().filter(|layer| !layer.is_empty()).collect()
  }

  /// Reads `key` and each numbered key after it while `section` holds them, passing over lines naming no sound.
  fn read_layer<'a>(section: &'a Section, key: &str) -> Vec<(&'a str, f32)> {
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

  /// Comma item `index` of `line`, trimmed.
  fn get_item(line: &str, index: usize) -> Option<&str> {
    line.split(',').nth(index).map(str::trim)
  }
}
