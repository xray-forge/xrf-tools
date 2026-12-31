use xrf_game_definition::DefinitionWriter;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::sound::sound_definition_import::SoundDefinitionImport;
use crate::sound::sound_line_import::SoundLineImport;

/// Import of a firearm section's sound lines.
pub(crate) struct WeaponSoundImport<'a> {
  /// Name of the firearm section.
  pub(crate) name: &'a str,
  pub(crate) section: ConfigSection<'a>,
  pub(crate) config: &'a ConfigReader<'a>,
  /// Whether the firearm takes a silencer or has one built in.
  pub(crate) is_suppressible: bool,
  /// Whether X-Ray plays its reloads by `snd_reload` and `snd_reload_1` alone (`CWeaponBM16::PlayReloadSound`).
  pub(crate) is_double_barrel: bool,
  /// Whether the firearm has a grenade launcher or takes one, which it is switched to and back.
  pub(crate) has_launcher: bool,
}

impl WeaponSoundImport<'_> {
  /// Key of the sound of a suppressed shot, as X-Ray spells it.
  pub(crate) const SUPPRESSED_SHOT: &'static str = "snd_silncer_shot";

  /// Key of the sound of switching to a launcher or back.
  const SWITCH_ATTACK: &'static str = "snd_switch";

  /// The same as [`Self::EVENTS`] of a launcher under the barrel.
  const LAUNCHER_EVENTS: [(&'static str, &'static str); 4] = [
    ("shot", "snd_shoot_grenade"),
    ("empty_click", "snd_empty"),
    ("reload", "snd_reload_grenade"),
    ("switch_attack", Self::SWITCH_ATTACK),
  ];

  /// Keys of the reloads that a double barrel never plays.
  const UNPLAYED_BY_BARRELS: [&'static str; 5] = [
    "snd_reload_empty",
    "snd_reload_misfire",
    "snd_reload_actor",
    "snd_reload_empty_actor",
    "snd_reload_misfire_actor",
  ];

  /// Field of each event and the key it is read from.
  const EVENTS: [(&'static str, &'static str); 27] = [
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
    ("switch_attack", Self::SWITCH_ATTACK),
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
    let lines: SoundLineImport<'_> = self.get_lines();

    weapon.start_part("sounds");

    for (event, key) in Self::EVENTS {
      if (key == Self::SUPPRESSED_SHOT && !self.is_suppressible)
        || (key == Self::SWITCH_ATTACK && !self.has_launcher)
        || (self.is_double_barrel && Self::UNPLAYED_BY_BARRELS.contains(&key))
      {
        continue;
      }

      if let Some(sound) = lines.add(key, sounds, notes) {
        weapon.write(event, sound);
      }
    }
  }

  /// Returns the sound of each event of the firearm's launcher, by its field, without the silent ones, and adds each to
  /// `sounds`.
  pub(crate) fn list_launcher(
    &self,
    sounds: &mut SoundDefinitionImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<(&'static str, String)> {
    let lines: SoundLineImport<'_> = self.get_lines();

    Self::LAUNCHER_EVENTS
      .iter()
      .filter_map(|(event, key)| Some((*event, lines.add(key, sounds, notes)?)))
      .collect()
  }

  fn get_lines(&self) -> SoundLineImport<'_> {
    SoundLineImport {
      name: self.name,
      section: self.section,
      config: self.config,
    }
  }
}
