use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use xrf_fs::{File, OpenOptions, StagedFile};
use xrf_testing::GeneratedResources;

use crate::app_cache::AppCache;
use crate::app_cache_eviction::AppCacheEviction;
use crate::app_cache_policy::{AppCachePolicy, DEFAULT_APP_CACHE_POLICY};
use crate::app_cache_store::AppCacheStore;
use crate::stats::app_cache_stats::AppCacheStats;
use crate::stats::app_cache_store_usage::AppCacheStoreUsage;
use crate::stats::app_cache_usage::AppCacheUsage;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn caches(name: &str) -> (AppCache, PathBuf) {
  let root: PathBuf = GeneratedResources::path(&format!("app_cache/{name}"));

  let _ = xrf_fs::remove_dir_all(&root);

  (AppCache::new(root.clone()), root)
}

fn keep(root: &Path, store: &AppCacheStore, entry: &str, bytes: usize, age: Duration) -> PathBuf {
  let path: PathBuf = root.join(store.get_name()).join(entry);

  store.write(entry, &vec![7; bytes]).expect("the entry is written");
  set_last_use(&path, age);

  path
}

fn set_last_use(path: &Path, age: Duration) {
  OpenOptions::new()
    .write(true)
    .open(path)
    .and_then(|file| file.set_modified(SystemTime::now() - age))
    .expect("the entry's last use is set");
}

fn last_use_age(path: &Path) -> Duration {
  xrf_fs::metadata(path)
    .and_then(|metadata| metadata.modified())
    .expect("the entry has a last use")
    .elapsed()
    .unwrap_or_default()
}

#[test]
fn removes_what_went_unused_past_the_age_and_keeps_the_rest() {
  let (cache, root) = caches("unused_past_the_age");
  let renderer: AppCacheStore = cache.get_store("renderer");
  let materials: AppCacheStore = cache.get_store("materials");

  let fresh: PathBuf = keep(&root, &renderer, "fresh", 10, DAY);
  let stale: PathBuf = keep(&root, &renderer, "stale", 20, DAY * 9);
  let other: PathBuf = keep(&root, &materials, "zaton.json", 30, DAY * 30);

  let eviction: AppCacheEviction = cache.prune(DEFAULT_APP_CACHE_POLICY);

  assert_eq!(
    eviction,
    AppCacheEviction {
      is_done: true,
      removed_entries: 2,
      removed_bytes: 50,
      kept_entries: 1,
      kept_bytes: 10,
    }
  );
  assert!(fresh.exists());
  assert!(!stale.exists());
  assert!(!other.exists());
}

#[test]
fn removes_the_least_recently_used_until_the_rest_fit_the_limit() {
  let (cache, root) = caches("least_recently_used");
  let store: AppCacheStore = cache.get_store("renderer");

  keep(&root, &store, "oldest", 400, DAY * 3);
  keep(&root, &store, "older", 300, DAY * 2);

  let newest: PathBuf = keep(&root, &store, "newest", 300, DAY);
  let policy: AppCachePolicy = AppCachePolicy {
    unused_days: 7,
    size_limit: 550,
  };
  let eviction: AppCacheEviction = cache.prune(policy);

  assert_eq!((eviction.removed_entries, eviction.removed_bytes), (2, 700));
  assert_eq!((eviction.kept_entries, eviction.kept_bytes), (1, 300));
  assert!(newest.exists());
}

// An application's saved screenshots, logs, preferences and exports beside the caches must stay.
#[test]
fn removes_nothing_outside_the_cache_directory() {
  let data: PathBuf = GeneratedResources::path("app_cache/outside/appdata");
  let output: PathBuf = GeneratedResources::path("app_cache/outside/target");
  let root: PathBuf = data.join("cache");

  let _ = xrf_fs::remove_dir_all(GeneratedResources::path("app_cache/outside"));

  let cache: AppCache = AppCache::new(root.clone());
  let kept: Vec<PathBuf> = [
    data.join("level-viewer/screenshots/zaton.png"),
    data.join("level-viewer/sequences/rain/frame-000.png"),
    data.join("level-viewer/views/dusk.json"),
    data.join("logs/xrf-editor.log"),
    data.join("preferences.json"),
    output.join("exports/textures/wood.dds"),
  ]
  .into_iter()
  .collect();

  for path in &kept {
    xrf_fs::create_dir_all(path.parent().expect("a directory")).expect("its directory is made");
    xrf_fs::write(path, [1; 64]).expect("the file is written");
    set_last_use(path, DAY * 365);
  }

  let store: AppCacheStore = cache.get_store("renderer");
  let stale: PathBuf = keep(&root, &store, "pipelines", 64, DAY * 365);
  let policy: AppCachePolicy = AppCachePolicy {
    unused_days: 1,
    size_limit: 0,
  };

  assert_eq!(cache.prune(policy).removed_entries, 1);
  assert!(!stale.exists());
  assert!(kept.iter().all(|path| path.exists()), "{kept:?}");
}

#[test]
fn removes_a_write_its_process_left_unfinished_and_keeps_one_under_way() {
  let (cache, root) = caches("unfinished_writes");
  let store: AppCacheStore = cache.get_store("renderer");
  let entry: PathBuf = keep(&root, &store, "pipelines", 10, DAY);
  let leftover: PathBuf = StagedFile::name_sibling(&entry, "tmp").expect("a name");
  let under_way: PathBuf = StagedFile::name_sibling(&entry, "tmp").expect("a name");

  for path in [&leftover, &under_way] {
    xrf_fs::write(path, [1; 20]).expect("the staged write is made");
  }

  set_last_use(&leftover, Duration::from_secs(2 * 60 * 60));

  // Over the limit only while the leftover, the newer of the two, counts against it.
  let policy: AppCachePolicy = AppCachePolicy {
    unused_days: 7,
    size_limit: 10,
  };
  let eviction: AppCacheEviction = cache.prune(policy);

  assert_eq!((eviction.removed_entries, eviction.removed_bytes), (1, 20));
  assert_eq!((eviction.kept_entries, eviction.kept_bytes), (1, 10));
  assert!(!leftover.exists());
  assert!(under_way.exists());
  assert!(entry.exists());
}

#[test]
fn prunes_where_due_once_a_day() {
  let (cache, root) = caches("once_a_day");
  let store: AppCacheStore = cache.get_store("renderer");

  assert!(cache.prune_if_due(DEFAULT_APP_CACHE_POLICY).is_done);

  let stale: PathBuf = keep(&root, &store, "stale", 10, DAY * 30);

  assert!(!cache.prune_if_due(DEFAULT_APP_CACHE_POLICY).is_done);
  assert!(stale.exists());
  assert_eq!(cache.prune(DEFAULT_APP_CACHE_POLICY).removed_entries, 1);
}

#[test]
fn leaves_a_prune_another_instance_holds() {
  let (cache, root) = caches("held_by_another");

  xrf_fs::create_dir_all(&root).expect("the caches' directory is made");

  let lock: File = OpenOptions::new()
    .create(true)
    .truncate(false)
    .write(true)
    .open(root.join(".lock"))
    .expect("the lock opens");

  lock.lock().expect("the other instance holds the caches");

  assert!(!cache.prune(DEFAULT_APP_CACHE_POLICY).is_done);
}

#[test]
fn a_read_marks_a_stale_entry_used_and_leaves_a_fresh_one() {
  let (cache, root) = caches("read_marks_used");
  let store: AppCacheStore = cache.get_store("renderer");

  let stale: PathBuf = keep(&root, &store, "stale", 4, DAY * 5);
  let fresh: PathBuf = keep(&root, &store, "fresh", 4, Duration::from_secs(120));

  assert_eq!(store.read("stale"), Some(vec![7; 4]));
  assert_eq!(store.read("fresh"), Some(vec![7; 4]));
  assert_eq!(store.read("missing"), None);
  assert!(last_use_age(&stale) < Duration::from_secs(60));
  assert!(last_use_age(&fresh) >= Duration::from_secs(119));
}

#[test]
fn counts_each_clients_reads_and_writes_over_every_store_opened_for_it() {
  let (cache, root) = caches("counted");
  let renderer: AppCacheStore = cache.get_store("renderer");

  cache.get_store("materials");
  renderer.write("tracer", &[7; 10]).expect("the entry is written");
  // A directory in an entry's place exists but cannot be read or replaced.
  xrf_fs::create_dir_all(root.join("renderer/blocked/child")).expect("the directory is made");

  // Another thread reads through a clone, as the renderer does.
  let shared: AppCache = cache.clone();
  let read: Option<Vec<u8>> = std::thread::spawn(move || shared.get_store("renderer").read("tracer"))
    .join()
    .expect("the read ends");

  assert_eq!(read.map(|bytes| bytes.len()), Some(10));
  assert!(renderer.read("absent").is_none());
  assert!(renderer.read("blocked").is_none());
  assert!(renderer.write("blocked", &[7; 5]).is_err());

  let stats = cache.get_stats();

  assert_eq!(
    stats.get("renderer"),
    Some(&AppCacheStats {
      hits: 1,
      refused: 0,
      misses: 1,
      failed_reads: 1,
      read_bytes: 10,
      derive_time: Duration::ZERO,
      writes: 1,
      failed_writes: 1,
      written_bytes: 10,
    })
  );
  assert_eq!(stats.get("materials"), Some(&AppCacheStats::default()));
}

#[test]
fn measures_what_each_client_holds_and_when_the_caches_were_pruned() {
  let (cache, root) = caches("measured");

  assert_eq!(cache.measure(), AppCacheUsage::default());

  let renderer: AppCacheStore = cache.get_store("renderer");

  keep(&root, &renderer, "tracer", 10, DAY);
  keep(&root, &renderer, "nested/heights", 20, DAY);
  keep(&root, &cache.get_store("materials"), "zaton.json", 30, DAY);

  let usage: AppCacheUsage = cache.measure();

  assert_eq!(usage.stores.len(), 2);
  assert_eq!(
    usage.stores.get("renderer"),
    Some(&AppCacheStoreUsage { entries: 2, bytes: 30 })
  );
  assert_eq!(
    usage.stores.get("materials"),
    Some(&AppCacheStoreUsage { entries: 1, bytes: 30 })
  );
  assert_eq!(usage.last_prune, None);

  cache.prune(DEFAULT_APP_CACHE_POLICY);

  assert!(cache.measure().last_prune.is_some());
}
