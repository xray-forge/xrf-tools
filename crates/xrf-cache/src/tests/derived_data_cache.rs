use std::path::PathBuf;
use std::sync::Arc;

use xrf_testing::GeneratedResources;

use crate::{AppCache, AppCacheStore, DerivedDataCache, DerivedDataKey};

// A key names its data by its bucket and the digest of its inputs taken together, the revision among them.
#[test]
fn names_derived_data_by_its_bucket_and_inputs() {
  let key: DerivedDataKey = DerivedDataKey::of("height", &[&1_u32.to_le_bytes(), b"bump"]);

  assert_eq!(key.get_bucket(), "height");
  assert!(key.to_string().starts_with("height-"));
  assert_eq!(key.to_string().len(), "height-".len() + 32);
  assert_ne!(key, DerivedDataKey::of("height", &[&2_u32.to_le_bytes(), b"bump"]));
  assert_ne!(key, DerivedDataKey::of("tracer", &[&1_u32.to_le_bytes(), b"bump"]));
}

#[test]
fn keeps_derived_data_as_an_entry_of_its_client() {
  let directory: PathBuf = GeneratedResources::path("app_cache/derived_data/renderer");

  let _ = xrf_fs::remove_dir_all(&directory);

  let store: AppCacheStore = AppCacheStore::new("renderer", directory.clone());
  let key: DerivedDataKey = DerivedDataKey::new("height", [7; 16]);

  assert_eq!(store.get(key), None);

  store.put(key, b"heights");

  assert_eq!(store.get(key).as_deref(), Some(b"heights".as_slice()));
  assert!(directory.join(format!("{key}.bin")).is_file());
}

// A client reads what its cache keeps over what was packaged for it, and keeps only in its cache what it derives.
#[test]
fn reads_a_clients_cache_over_what_was_packaged_for_it() {
  let root: PathBuf = GeneratedResources::path("app_cache/derived_data/layers");
  let (caches, packaged) = (root.join("caches"), root.join("packaged"));
  let (shipped, kept, derived) = (
    DerivedDataKey::new("tracer", [1; 16]),
    DerivedDataKey::new("tracer", [2; 16]),
    DerivedDataKey::new("tracer", [3; 16]),
  );

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(packaged.join("level-collision")).expect("the packaged directory is made");
  xrf_fs::write(
    packaged.join("level-collision").join(format!("{shipped}.bin")),
    b"shipped",
  )
  .expect("written");
  xrf_fs::write(packaged.join("level-collision").join(format!("{kept}.bin")), b"stale").expect("written");

  let cache: AppCache = AppCache::new(caches.clone()).with_packaged(packaged.clone());
  let collision: Arc<dyn DerivedDataCache> = cache.open_derived_data("level-collision");

  cache.get_store("level-collision").put(kept, b"kept");
  collision.put(derived, b"derived");

  assert_eq!(collision.get(shipped).as_deref(), Some(b"shipped".as_slice()));
  assert_eq!(collision.get(kept).as_deref(), Some(b"kept".as_slice()));
  assert_eq!(collision.get(derived).as_deref(), Some(b"derived".as_slice()));
  assert!(!packaged.join("level-collision").join(format!("{derived}.bin")).exists());
  assert_eq!(
    AppCache::new(caches).open_derived_data("level-collision").get(shipped),
    None
  );
}
