use std::path::PathBuf;

use xrf_testing::GeneratedResources;

use crate::{AppCacheStore, DerivedDataCache, DerivedDataKey};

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
