use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_audio::AudioTransportId;
use xrf_collections::HashMap;

use crate::preview::preview_entry::PreviewEntry;

/// Previews by id, shared with the server's event sink.
#[derive(Clone, Default)]
pub(super) struct PreviewTable(Arc<Mutex<HashMap<AudioTransportId, PreviewEntry>>>);

impl PreviewTable {
  pub(super) fn lock(&self) -> MutexGuard<'_, HashMap<AudioTransportId, PreviewEntry>> {
    self.0.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
