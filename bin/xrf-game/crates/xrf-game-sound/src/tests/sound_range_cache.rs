//! Reads how far each sound carries once, prefetched or when needed, keeping why one does not read.

use std::sync::Arc;

use xrf_job::testing::create_test_pool;

use crate::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use crate::range::sound_range_cache::SoundRangeCache;

fn source() -> Arc<FixtureSoundRanges> {
  Arc::new(FixtureSoundRanges::new([("shot", 90.0), ("step", 15.0)]))
}

#[test]
fn reads_each_sound_once_keeping_why_one_did_not_read() {
  let source: Arc<FixtureSoundRanges> = source();
  let mut cache: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  for _ in 0..2 {
    assert_eq!(cache.find_or_read("shot"), Ok(90.0));
    assert!(
      cache
        .find_or_read("missing")
        .is_err_and(|reason| reason.contains("'missing'"))
    );
  }

  assert_eq!(source.count_reads(), 2);

  cache.clear();

  assert_eq!(cache.find_or_read("shot"), Ok(90.0));
  assert_eq!(source.count_reads(), 3, "read again once cleared");
}

#[test]
fn prefetches_each_sound_named_once_and_answers_as_a_cold_cache_does() {
  let source: Arc<FixtureSoundRanges> = source();
  let mut cache: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  create_test_pool(1).install(|| cache.prefetch(["shot", "step", "shot", "missing"]));

  assert_eq!((cache.count_read(), cache.count_refused()), (3, 1));
  assert_eq!(source.count_reads(), 3);

  let mut cold: SoundRangeCache = SoundRangeCache::new(Arc::clone(&source) as _);

  for reference in ["shot", "step", "missing"] {
    assert_eq!(
      cache.find_or_read(reference),
      cold.find_or_read(reference),
      "{reference}"
    );
  }

  assert_eq!(source.count_reads(), 6, "the cold cache alone read again");
}
