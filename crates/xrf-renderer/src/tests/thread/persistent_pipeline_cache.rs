use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_renderer_scene::fixtures::test_context::create_test_context;

use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;

/// Host's cache holding one entry, whatever its key.
struct SingleEntryCache {
  data: Mutex<Option<Vec<u8>>>,
}

impl SingleEntryCache {
  fn take(&self) -> Option<Vec<u8>> {
    self.data.lock().unwrap().take()
  }
}

impl DerivedDataCache for SingleEntryCache {
  fn get(&self, _key: DerivedDataKey) -> Option<Vec<u8>> {
    self.data.lock().unwrap().clone()
  }

  fn refuse(&self, _key: DerivedDataKey) {}

  fn note_derived(&self, _key: DerivedDataKey, _elapsed: Duration) {}

  fn put(&self, _key: DerivedDataKey, bytes: &[u8]) {
    *self.data.lock().unwrap() = Some(bytes.to_vec());
  }
}

#[test]
fn saves_pipelines_whose_data_changed_even_when_it_shrank() {
  let Some(context) = create_test_context("to keep pipelines of") else {
    return;
  };

  // Metal has no such cache.
  if !context.device.features().contains(wgpu::Features::PIPELINE_CACHE) {
    return;
  }

  let damaged: Vec<u8> = vec![7; 1 << 20];
  let derived_data: Arc<SingleEntryCache> = Arc::new(SingleEntryCache {
    data: Mutex::new(Some(damaged.clone())),
  });
  let host: Arc<dyn DerivedDataCache> = Arc::clone(&derived_data) as Arc<dyn DerivedDataCache>;
  let pipelines: PersistentPipelineCache = PersistentPipelineCache::open(&context, Some(&host));

  assert!(!pipelines.is_unsaved());

  pipelines.save();

  let saved: Vec<u8> = derived_data.take().expect("the data saved");

  assert!(saved.len() < damaged.len());

  pipelines.save();

  assert_eq!(derived_data.take(), None, "unchanged data is not saved again");
}
