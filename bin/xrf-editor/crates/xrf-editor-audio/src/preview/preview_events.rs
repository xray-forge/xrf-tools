use std::sync::MutexGuard;

use xrf_audio::{AudioEvent, AudioEventSink, AudioTransportId};
use xrf_collections::HashMap;

use crate::preview::preview_entry::PreviewEntry;
use crate::preview::preview_table::PreviewTable;

/// Event sink of the server, which sends each preview's state to the watching page. It holds the table and not the
/// server.
#[derive(Clone, Default)]
pub struct PreviewEvents {
  pub(super) previews: PreviewTable,
}

impl AudioEventSink for PreviewEvents {
  fn send(&mut self, event: AudioEvent) {
    match event {
      AudioEvent::TransportChanged { id, state } => {
        let mut previews: MutexGuard<'_, HashMap<AudioTransportId, PreviewEntry>> = self.previews.lock();

        if let Some(entry) = previews.get_mut(&id)
          && let Some(watcher) = &entry.watcher
          // The channel of a closed page refuses the state, so the preview is no longer watched.
          && watcher.send(state).is_err()
        {
          entry.watcher = None;
        }
      }
    }
  }
}
