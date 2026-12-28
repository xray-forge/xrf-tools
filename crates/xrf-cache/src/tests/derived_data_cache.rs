use std::path::PathBuf;

use xrf_testing::GeneratedResources;

use crate::{AppCache, AppCacheStats, AppCacheStore, DerivedDataCache, DerivedDataKey};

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
  let root: PathBuf = GeneratedResources::path("app_cache/derived_data");

  let _ = xrf_fs::remove_dir_all(&root);

  let store: AppCacheStore = AppCache::new(root.clone()).get_store("renderer");
  let key: DerivedDataKey = DerivedDataKey::new("height", [7; 16]);

  assert_eq!(store.get(key), None);

  store.put(key, b"heights");

  assert_eq!(store.get(key).as_deref(), Some(b"heights".as_slice()));
  assert!(root.join("renderer").join(format!("{key}.bin")).is_file());
}

#[test]
fn counts_a_refused_entry_apart_from_the_hits() {
  let root: PathBuf = GeneratedResources::path("app_cache/refused");

  let _ = xrf_fs::remove_dir_all(&root);

  let cache: AppCache = AppCache::new(root);
  let store: AppCacheStore = cache.get_store("renderer");
  let key: DerivedDataKey = DerivedDataKey::new("height", [7; 16]);

  store.put(key, b"damaged");
  assert!(store.get(key).is_some());
  store.refuse(key);
  store.put(key, b"heights");
  assert!(store.get(key).is_some());

  assert_eq!(
    cache.get_stats().get("renderer"),
    Some(&AppCacheStats {
      hits: 1,
      refused: 1,
      read_bytes: 14,
      writes: 2,
      written_bytes: 14,
      ..AppCacheStats::default()
    })
  );
}
