use std::path::PathBuf;

use xrf_directories::DataDirectories;

use crate::directories::game_directories::GameDirectories;

#[test]
fn keeps_its_own_files_in_appdata_then_its_local_data_as_the_desktop_app_does() {
  let data: PathBuf = PathBuf::from("data");

  assert_eq!(
    GameDirectories::new(Some(data.clone())).get_own_directories(),
    DataDirectories::new(Some(data)).get_app_data_directories()
  );
}

#[test]
fn reads_its_settings_from_its_own_directories() {
  let directories: GameDirectories = GameDirectories::new(Some(PathBuf::from("data")));

  assert_eq!(
    directories.get_settings_files(),
    directories
      .get_own_directories()
      .into_iter()
      .map(|directory| directory.join("settings.ltx"))
      .collect::<Vec<PathBuf>>()
  );
}

#[test]
fn keeps_its_caches_in_a_directory_of_their_own_apart_from_the_desktop_app() {
  let directories: GameDirectories = GameDirectories::new(Some(PathBuf::from("data")));
  let own: PathBuf = directories
    .get_own_directories()
    .into_iter()
    .next()
    .expect("an own data directory");

  assert_eq!(directories.get_cache_root(), Some(own.join("cache").join("game")));
}
