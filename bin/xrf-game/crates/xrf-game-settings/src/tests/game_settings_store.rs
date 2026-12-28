use crate::game_audio_settings::GameAudioSettings;
use crate::game_loaded_settings::GameLoadedSettings;
use crate::game_preset::GamePreset;
use crate::game_settings::GameSettings;
use crate::game_settings_changes::GameSettingsChanges;
use crate::game_settings_group::GameSettingsGroup;
use crate::game_settings_store::GameSettingsStore;

#[test]
fn sets_a_setting_and_keeps_its_group_as_changed_until_taken() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());

  assert_eq!(
    store.set("view.shadows.resolution", "1024").map(|entry| entry.value),
    Ok(String::from("1024"))
  );
  assert_eq!(
    store.set("window.width", "1600").map(|entry| entry.value),
    Ok(String::from("1600"))
  );
  assert_eq!(store.get().view.shadows.resolution, 1024);
  assert_eq!(store.count_unsaved(), 2);

  let changes: GameSettingsChanges = store.take_changes();

  assert!(changes.has(GameSettingsGroup::View) && changes.has(GameSettingsGroup::Window));
  assert!(!changes.has_any(&[GameSettingsGroup::Render, GameSettingsGroup::Upscaling]));
  assert!(store.take_changes().is_empty());
}

#[test]
fn leaves_the_settings_and_their_changes_as_they_are_for_a_value_a_setting_does_not_take() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());

  assert!(store.set("view.shadows.resolution", "high").is_err());
  assert!(store.set("view.nothing", "1").is_err());
  assert_eq!(store.get(), &GamePreset::High.get_settings());
  assert!(store.take_changes().is_empty());
  assert_eq!(store.count_unsaved(), 0);
}

#[test]
fn lists_only_the_settings_unlike_the_presets() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());

  assert!(store.get_changed_entries().is_empty());

  store.set("view.shadows.resolution", "1024").expect("a resolution");

  assert_eq!(
    store
      .get_changed_entries()
      .iter()
      .map(|entry| format!("{} {}", entry.path, entry.value))
      .collect::<Vec<String>>(),
    ["view.shadows.resolution 1024"]
  );
}

#[test]
fn saves_nothing_where_nothing_changed() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());

  assert_eq!(store.save().ok(), Some(None));
}

#[test]
fn keeps_the_preset_its_settings_start_from() {
  let loaded: GameLoadedSettings = GameSettings::load(&[], Some(GamePreset::Ultra), &[]);
  let mut store: GameSettingsStore = GameSettingsStore::new(loaded, Vec::new());

  assert_eq!(store.get(), &GamePreset::Ultra.get_settings());

  store.set("view.shadows.resolution", "1024").expect("set");

  assert_eq!(store.get_preset(), GamePreset::Ultra);
}

#[test]
fn groups_a_path_by_its_first_part() {
  assert_eq!(
    GameSettingsGroup::of_path("render.backend"),
    Some(GameSettingsGroup::Render)
  );
  assert_eq!(
    GameSettingsGroup::of_path("upscaling.mode"),
    Some(GameSettingsGroup::Upscaling)
  );
  assert_eq!(
    GameSettingsGroup::of_path("audio.volumes.music"),
    Some(GameSettingsGroup::Audio)
  );
  assert_eq!(
    GameSettingsGroup::of_path("world.grass.shot_radius"),
    Some(GameSettingsGroup::World)
  );
  assert_eq!(
    GameSettingsGroup::of_path("interface.item_pictures.source"),
    Some(GameSettingsGroup::Interface)
  );
  assert_eq!(
    GameSettingsGroup::of_path("streaming.preload_range"),
    Some(GameSettingsGroup::Streaming)
  );
  assert_eq!(
    GameSettingsGroup::of_path("cache.is_enabled"),
    Some(GameSettingsGroup::Cache)
  );
  assert_eq!(GameSettingsGroup::of_path("sound.volume"), None);
}

#[test]
fn holds_each_volume_between_silent_and_full_as_an_audio_change() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());
  let mut set = |path: &str, value: &str| store.set(path, value).map(|entry| entry.value);

  assert_eq!(set("audio.volumes.music", "0.25"), Ok(String::from("0.25")));
  assert_eq!(set("audio.volumes.world", "2"), Ok(String::from("1")));
  assert_eq!(set("audio.volumes.master", "-0.5"), Ok(String::from("0")));
  assert!(set("audio.volumes.ambience", "loud").is_err());
  assert!(store.get().audio.volumes.music.eq(&0.25));
  assert!(
    store.get().audio.volumes.ambience.eq(&1.0),
    "a refused value leaves it full"
  );
  assert!(store.take_changes().has(GameSettingsGroup::Audio));
}

#[test]
fn starts_every_volume_full_as_the_mixer_does() {
  let settings = GamePreset::High.get_settings();

  assert_eq!(
    settings.audio.volumes.get_gains(),
    xrf_audio_scene::AudioGains::default()
  );
}

#[test]
fn starts_silent_in_the_background_and_holds_its_share_between_silent_and_full() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::High), Vec::new());

  assert_eq!(store.get().audio.get_gains(true).master, 0.0);
  assert_eq!(
    store.get().audio.get_gains(false),
    xrf_audio_scene::AudioGains::default()
  );

  let mut set = |path: &str, value: &str| store.set(path, value).map(|entry| entry.value);

  assert_eq!(set("audio.background", "0.25"), Ok(String::from("0.25")));
  assert_eq!(set("audio.background", "2"), Ok(String::from("1")));
  assert_eq!(set("audio.background", "-1"), Ok(String::from("0")));
  assert!(store.take_changes().has(GameSettingsGroup::Audio));
}

#[test]
fn reads_audio_settings_stored_before_the_background_share_as_silent() {
  let audio: GameAudioSettings =
    serde_json::from_str(r#"{"volumes":{"master":1,"music":1,"ambience":1,"world":1,"previews":1}}"#)
      .expect("audio settings");

  assert_eq!(audio.background, 0.0);
}
