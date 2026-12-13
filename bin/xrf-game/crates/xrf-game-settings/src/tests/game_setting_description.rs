use crate::game_preset::GamePreset;
use crate::game_setting_description::GameSettingDescription;
use crate::game_setting_kind::GameSettingKind;
use crate::game_settings::GameSettings;

/// Describes the High preset's setting at `path`.
fn describe(path: &str) -> GameSettingDescription {
  GameSettingDescription::of(&GamePreset::High.get_settings(), path).expect("a setting")
}

#[test]
fn says_a_whole_number_is_held_between_the_bounds_its_schema_describes() {
  let texture_lod: GameSettingDescription = describe("render.texture_lod");

  assert_eq!(texture_lod.kind, GameSettingKind::WholeNumber);
  assert_eq!(texture_lod.get_lines(), ["a whole number, held from 0 to 4"]);
  assert_eq!(
    describe("world.grass.benders").get_lines(),
    ["a whole number, held from 1 to 15"]
  );
}

#[test]
fn says_a_fraction_is_held_between_its_bounds() {
  let master: GameSettingDescription = describe("audio.volumes.master");

  assert_eq!(master.kind, GameSettingKind::Number);
  assert_eq!(master.get_lines(), ["a number, held from 0.0 to 1.0"]);
  assert_eq!(
    describe("audio.background").get_lines(),
    ["a number, held from 0.0 to 1.0"]
  );
  assert_eq!(
    describe("input.sensitivity").get_lines(),
    ["a number, held from 0.00001 to 0.1"]
  );
}

#[test]
fn says_what_none_means_for_an_optional_number_or_choice() {
  assert_eq!(
    describe("render.frame_rate.background_limit").get_lines(),
    ["a whole number, held from 0 to 360", "or none: the foreground limit"]
  );
  assert_eq!(
    describe("render.backend").get_lines(),
    ["one of d3d12, vulkan, metal", "or none: the first that starts"]
  );
}

#[test]
fn probes_what_no_schema_describes() {
  assert_eq!(describe("input.bindings.forward").kind, GameSettingKind::Text);
  assert_eq!(describe("window.width").kind, GameSettingKind::WholeNumber);
}

#[test]
fn lists_the_words_a_variant_takes_as_the_settings_file_writes_them() {
  let mode: GameSettingDescription = describe("window.mode");

  assert_eq!(mode.kind, GameSettingKind::Variant);
  assert_eq!(mode.variants, ["windowed", "fullscreen"]);
  assert_eq!(mode.get_lines(), ["one of windowed, fullscreen"]);
}

#[test]
fn describes_every_setting_it_lists_and_no_group_or_unknown_path() {
  let settings: GameSettings = GamePreset::High.get_settings();

  for entry in settings.get_entries() {
    let described: GameSettingDescription = GameSettingDescription::of(&settings, &entry.path).expect("described");

    if entry.value == "true" || entry.value == "false" {
      assert_eq!(described.kind, GameSettingKind::Flag, "{}", entry.path);
    }

    if described.kind == GameSettingKind::Variant {
      assert!(
        described.variants.contains(&entry.value) || (entry.value == GameSettings::UNSET && described.none.is_some()),
        "{} = {}",
        entry.path,
        entry.value
      );
    }
  }

  assert_eq!(GameSettingDescription::of(&settings, "view.shadows"), None);
  assert_eq!(GameSettingDescription::of(&settings, "view.shadows.nothing"), None);
}
