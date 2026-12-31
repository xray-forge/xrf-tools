//! Cached reads of sound ranges.

use std::sync::Arc;

use xrf_game_contract::SoundReference;
use xrf_job::testing::create_test_pool;

use crate::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use crate::range::sound_range_cache::SoundRangeCache;

fn source() -> Arc<FixtureSoundRanges> {
  Arc::new(FixtureSoundRanges::new([("shot", 90.0)]).with_paths([("shot", 60.0), ("step", 15.0)]))
}

fn definition(name: &str) -> SoundReference {
  SoundReference::Definition(String::from(name))
}

fn path(path: &str) -> SoundReference {
  SoundReference::Path(String::from(path))
}

#[test]
fn reads_each_sound_once_keeping_why_one_did_not_read() {
  let source: Arc<FixtureSoundRanges> = source();
  let mut cache: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  for _ in 0..2 {
    assert_eq!(cache.find_or_read(&definition("shot")), Ok(90.0));
    assert!(
      cache
        .find_or_read(&definition("missing"))
        .is_err_and(|reason| reason.contains("'missing'"))
    );
  }

  assert_eq!(source.count_reads(), 2);

  cache.clear();

  assert_eq!(cache.find_or_read(&definition("shot")), Ok(90.0));
  assert_eq!(source.count_reads(), 3, "read again once cleared");
}

#[test]
fn prefetches_each_sound_named_once_and_answers_as_a_cold_cache_does() {
  let source: Arc<FixtureSoundRanges> = source();
  let mut cache: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  create_test_pool(1).install(|| cache.prefetch(["shot", "shot", "missing"], ["step", "shot"]));

  assert_eq!(
    (cache.count_read(), cache.count_refused()),
    (4, 1),
    "a definition is no recording of its name"
  );
  assert_eq!(source.count_reads(), 4);

  assert_eq!(cache.find_or_read(&definition("shot")), Ok(90.0));
  assert_eq!(cache.find_or_read(&path("shot")), Ok(60.0));

  let mut cold: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  for reference in [
    &definition("shot"),
    &path("step"),
    &path("shot"),
    &definition("missing"),
  ] {
    assert_eq!(
      cache.find_or_read(reference),
      cold.find_or_read(reference),
      "{reference:?}"
    );
  }

  assert_eq!(source.count_reads(), 8, "the cold cache alone read again");
}
