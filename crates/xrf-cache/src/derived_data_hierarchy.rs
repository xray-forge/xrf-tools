use std::sync::Arc;

use crate::derived_data_cache::DerivedDataCache;
use crate::derived_data_key::DerivedDataKey;

/// Derived data read through layers in order, the first keeping a key answering, and handed to every layer to keep: a
/// client's application cache over what was packaged with the application. A layer that misses is not filled from a
/// later one, as every layer is on the local disk and reads as fast.
pub(crate) struct DerivedDataHierarchy {
  layers: Vec<Arc<dyn DerivedDataCache>>,
}

impl DerivedDataHierarchy {
  /// The hierarchy of `layers`, read first to last.
  pub(crate) fn new(layers: Vec<Arc<dyn DerivedDataCache>>) -> Self {
    Self { layers }
  }
}

impl DerivedDataCache for DerivedDataHierarchy {
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>> {
    self.layers.iter().find_map(|layer| layer.get(key))
  }

  fn put(&self, key: DerivedDataKey, bytes: &[u8]) {
    for layer in &self.layers {
      layer.put(key, bytes);
    }
  }
}
