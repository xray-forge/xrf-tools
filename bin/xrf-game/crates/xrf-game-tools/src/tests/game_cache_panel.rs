use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_cache::{AppCache, DerivedDataKey};
use xrf_game_devtools::DevtoolsProperty;
use xrf_game_presentation::GameFrameTimes;
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_testing::GeneratedResources;

use crate::devtools::game_cache_panel::GameCachePanel;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::tests::fixtures::create_lent;

fn fill(panel: &mut GameCachePanel, cache: Option<&AppCache>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    cache,
    ..create_lent(&store, &frame_times)
  });
}

fn find_property<'a>(panel: &'a GameCachePanel, label: &str) -> Option<&'a str> {
  panel
    .get_cache()
    .properties
    .iter()
    .find(|property| property.label == label)
    .map(|DevtoolsProperty { value, .. }| value.as_str())
}

#[test]
fn tells_what_each_store_gave_the_run_and_then_what_it_holds() {
  let root: PathBuf = GeneratedResources::path("cache_panel/counted");
  let _ = xrf_fs::remove_dir_all(&root);
  let cache: AppCache = AppCache::new(root.clone());
  let renderer = cache.open_derived_data("renderer");
  let key: DerivedDataKey = DerivedDataKey::new("tracer", [7; 16]);

  assert!(renderer.get(key).is_none());
  renderer.put(key, &vec![7; 3 << 20]);
  assert!(renderer.get(key).is_some());
  assert!(renderer.get(key).is_some());
  renderer.refuse(key);
  renderer.note_derived(key, Duration::from_millis(250));
  // A store of an earlier run, which this one never opened.
  AppCache::new(root.clone())
    .open_derived_data("level-collision")
    .put(key, &vec![7; 1 << 20]);

  let mut panel: GameCachePanel = GameCachePanel::default();

  fill(&mut panel, Some(&cache));

  assert_eq!(find_property(&panel, "State"), Some("on"));
  assert_eq!(
    find_property(&panel, "Folder"),
    Some(root.display().to_string().as_str())
  );
  assert_eq!(find_property(&panel, "On disk"), Some("measuring"));
  assert_eq!(
    panel.get_cache().stores.get_rows(),
    [["renderer", "1", "1", "1", "0.25", "6.0", "1", "3.0", "0", "-", "-"]]
  );

  let deadline: Instant = Instant::now() + Duration::from_secs(10);

  while find_property(&panel, "Last prune").is_none() {
    assert!(Instant::now() < deadline, "the caches were never measured");
    std::thread::sleep(Duration::from_millis(1));
    fill(&mut panel, Some(&cache));
  }

  assert_eq!(find_property(&panel, "On disk"), Some("4.0 of 5120 MiB"));
  assert_eq!(find_property(&panel, "Last prune"), Some("never"));
  assert_eq!(
    panel.get_cache().stores.get_rows(),
    [
      [
        "level-collision",
        "0",
        "0",
        "0",
        "0.00",
        "0.0",
        "0",
        "0.0",
        "0",
        "1",
        "1.0"
      ],
      ["renderer", "1", "1", "1", "0.25", "6.0", "1", "3.0", "0", "1", "3.0"]
    ]
  );

  // Reopened, it measures again rather than show what the disk held before.
  panel.shut();
  fill(&mut panel, Some(&cache));

  assert_eq!(find_property(&panel, "On disk"), Some("measuring"));
}

#[test]
fn tells_that_a_run_without_caches_derives_everything_again() {
  let mut panel: GameCachePanel = GameCachePanel::default();

  fill(&mut panel, None);

  assert_eq!(
    find_property(&panel, "State"),
    Some("off: every load derives its data again")
  );
  assert!(panel.get_cache().stores.is_empty());
}
