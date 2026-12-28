use std::borrow::Cow;
use std::cell::Cell;
use std::path::PathBuf;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_testing::GeneratedResources;

use crate::{AppCache, AppCacheStats, AppCacheStore, DerivedData, DerivedDataCache, DerivedDataKey};

/// Text that counts how often it is derived.
#[derive(Default)]
struct DerivedText {
  derived: Cell<u32>,
  is_unsaved: bool,
}

impl DerivedText {
  const TEXT: &'static str = "derived";
  const DERIVE_TIME: Duration = Duration::from_millis(2);

  fn create_key() -> DerivedDataKey {
    DerivedDataKey::new("text", [7; 16])
  }
}

impl DerivedData for DerivedText {
  type Value = String;

  fn get_label(&self) -> String {
    String::from("a text")
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    Ok(Self::create_key())
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<String> {
    String::from_utf8(bytes).map_err(|error| XrfError::invalid(error.to_string()))
  }

  fn derive(&self) -> XrfResult<String> {
    self.derived.set(self.derived.get() + 1);
    std::thread::sleep(Self::DERIVE_TIME);

    Ok(String::from(Self::TEXT))
  }

  fn save<'a>(&self, value: &'a String) -> XrfResult<Cow<'a, [u8]>> {
    if self.is_unsaved {
      return Err(XrfError::invalid("a text that cannot be saved"));
    }

    Ok(Cow::Borrowed(value.as_bytes()))
  }
}

fn create_store(name: &str) -> (AppCache, AppCacheStore) {
  let root: PathBuf = GeneratedResources::path(&format!("derived_data/{name}"));

  let _ = xrf_fs::remove_dir_all(&root);

  let cache: AppCache = AppCache::new(root);
  let store: AppCacheStore = cache.get_store("texts");

  (cache, store)
}

fn get_stats(cache: &AppCache) -> AppCacheStats {
  cache.get_stats().get("texts").copied().expect("the store's counts")
}

#[test]
fn derives_data_once_and_restores_it_after() {
  let (cache, store) = create_store("restored");
  let text: DerivedText = DerivedText::default();

  assert_eq!(text.read(Some(&store)).unwrap(), DerivedText::TEXT);
  assert_eq!(text.read(Some(&store)).unwrap(), DerivedText::TEXT);
  assert_eq!(text.derived.get(), 1);

  let stats: AppCacheStats = get_stats(&cache);

  assert_eq!((stats.hits, stats.misses, stats.writes), (1, 1, 1));
  assert!(stats.derive_time >= DerivedText::DERIVE_TIME);
}

#[test]
fn refuses_and_replaces_what_does_not_restore() {
  let (cache, store) = create_store("replaced");
  let text: DerivedText = DerivedText::default();

  store.put(DerivedText::create_key(), &[0xFF]);

  assert_eq!(text.read(Some(&store)).unwrap(), DerivedText::TEXT);
  assert_eq!(
    store.get(DerivedText::create_key()).as_deref(),
    Some(DerivedText::TEXT.as_bytes())
  );

  let stats: AppCacheStats = get_stats(&cache);

  assert_eq!((stats.hits, stats.refused, stats.misses), (1, 1, 0));
}

#[test]
fn returns_a_value_it_cannot_keep() {
  let (cache, store) = create_store("unsaved");
  let text: DerivedText = DerivedText {
    is_unsaved: true,
    ..DerivedText::default()
  };

  assert_eq!(text.read(Some(&store)).unwrap(), DerivedText::TEXT);
  assert_eq!(get_stats(&cache).writes, 0);
}

#[test]
fn derives_every_time_without_a_cache() {
  let text: DerivedText = DerivedText::default();

  assert_eq!(text.read(None).unwrap(), DerivedText::TEXT);
  assert_eq!(text.read(None).unwrap(), DerivedText::TEXT);
  assert_eq!(text.derived.get(), 2);
}
