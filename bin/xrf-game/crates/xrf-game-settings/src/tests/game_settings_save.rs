use std::path::PathBuf;

use xrf_ltx::Ltx;

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

/// Returns a missing settings file path in its own temporary directory.
fn create_file(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-settings-{name}-{}", std::process::id()));

  let _ = xrf_fs::remove_dir_all(&directory);

  directory.join("settings.ltx")
}

fn change(path: &str, value: &str) -> GameSettingEntry {
  GameSettingEntry {
    path: String::from(path),
    value: String::from(value),
  }
}

/// Returns the High preset with a smaller shadow map and unshadowed grass.
fn create_changed() -> GameSettings {
  let mut settings: GameSettings = GamePreset::High.get_settings();

  settings
    .set_entry("view.shadows.resolution", "1024")
    .expect("a resolution");
  settings.set_entry("view.grass.is_shadowed", "false").expect("a flag");
  settings
}

#[test]
fn writes_the_adapter_as_one_key_of_its_group_and_reads_it_back() {
  let mut settings: GameSettings = GamePreset::High.get_settings();

  settings.set_entry("render.gpu", "10de:2684").expect("an adapter");

  let ltx: Ltx = settings.create_settings_ltx(GamePreset::High);
  let read: GameSettings = GamePreset::High
    .get_settings()
    .merge(&GameSettings::read_settings_ltx(&ltx, "test").overrides);

  assert_eq!(ltx.get_from("render", "gpu"), Some("10de:2684"));
  assert_eq!(read, settings);
}

#[test]
fn writes_the_preset_and_only_what_differs_from_it() {
  let preset: GameSettings = GamePreset::High.get_settings();
  let changed: GameSettings = create_changed();
  let ltx: Ltx = changed.create_settings_ltx(GamePreset::High);

  assert_eq!(
    ltx.sections().collect::<Vec<&str>>(),
    vec!["settings", "view.grass", "view.shadows"]
  );
  assert_eq!(ltx.get_from("settings", "preset"), Some("high"));
  assert_eq!(ltx.get_from("view.shadows", "resolution"), Some("1024"));
  assert_eq!(ltx.get_from("view.grass", "is_shadowed"), Some("false"));
  assert_eq!(preset.create_settings_ltx(GamePreset::High).sections().count(), 1);
}

#[test]
fn saves_changes_over_the_files_own_settings_and_reads_them_back() {
  let file: PathBuf = create_file("over");

  // A first save makes the file.
  GameSettings::save_changes(
    std::slice::from_ref(&file),
    &[change("view.shadows.resolution", "1024")],
  )
  .expect("saved");
  // A run's own arguments are not saved: only the changes given are.
  let run: GameSettings = GameSettings::load(
    std::slice::from_ref(&file),
    None,
    &[String::from("view.grass.radius=100")],
  )
  .settings;

  assert_eq!(run.view.shadows.resolution, 1024);
  assert!((run.view.grass.radius - 100.0).abs() < 1e-6);

  let written: PathBuf = GameSettings::save_changes(
    std::slice::from_ref(&file),
    &[change("view.grass.is_shadowed", "false")],
  )
  .expect("saved");
  let read: GameSettings = GameSettings::load(std::slice::from_ref(&file), None, &[]).settings;
  let expected: GameSettings = create_changed();

  assert_eq!(written, file);
  assert_eq!(read, expected);

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}

#[test]
fn saves_a_volume_and_reads_it_back_under_a_runs_own_argument() {
  let file: PathBuf = create_file("volumes");

  GameSettings::save_changes(std::slice::from_ref(&file), &[change("audio.volumes.music", "0.5")]).expect("saved");

  let read: GameSettings = GameSettings::load(
    std::slice::from_ref(&file),
    None,
    &[String::from("audio.volumes.world=3")],
  )
  .settings;
  let text: String = xrf_fs::read_to_string(&file).expect("written");

  assert!(text.contains("[audio.volumes]"), "{text}");
  assert!((read.audio.volumes.music - 0.5).abs() < 1e-6);
  assert!((read.audio.volumes.world - 1.0).abs() < 1e-6, "held to full");
  assert!((read.audio.volumes.master - 1.0).abs() < 1e-6);

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}
