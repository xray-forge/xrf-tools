use std::path::{Path, PathBuf};

use crate::data_cache::DataCache;

#[test]
fn keeps_each_applications_caches_in_a_directory_of_its_own() {
  assert_eq!(DataCache::Game.get_path(), Path::new("cache").join("game"));
  assert_eq!(DataCache::Editor.get_path(), Path::new("cache").join("editor"));
}

#[test]
fn finds_the_caches_a_path_lies_in_with_its_path_within_them() {
  let pipelines: PathBuf = Path::new("cache")
    .join("editor")
    .join("renderer")
    .join("vulkan_pipelines");

  assert_eq!(
    DataCache::find(&pipelines),
    Some((
      DataCache::Editor,
      Path::new("renderer").join("vulkan_pipelines").as_path()
    ))
  );
  assert_eq!(
    DataCache::find(&Path::new("cache").join("game")),
    Some((DataCache::Game, Path::new("")))
  );
  assert_eq!(DataCache::find(&Path::new("cache").join("other").join("a.bin")), None);
  assert_eq!(DataCache::find(Path::new("logs")), None);
}
