use std::sync::{Mutex, PoisonError};

use xrf_collections::HashMap;

use crate::vfs::trace::{XrayReadTraceEntry, XrayReadTraceHotPath, XrayReadTraceSummary};

/// Physical reads per path, showing whether a run reads the same bytes more than once.
///
/// Recording takes a lock on every read, so it is off by default. A read served from a retained value is not physical
/// and is not counted.
#[derive(Debug, Default)]
pub struct XrayReadTrace {
  entries: Mutex<HashMap<String, XrayReadTraceEntry>>,
}

impl XrayReadTrace {
  /// Records one physical read of a logical path.
  pub fn record(&self, logical_path: &str, bytes: u64) {
    let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
    let entry: &mut XrayReadTraceEntry = entries.entry(logical_path.to_owned()).or_default();

    entry.reads += 1;
    entry.bytes += bytes;
    entry.size = bytes;
  }

  /// Returns the number of paths read at least once.
  pub fn len(&self) -> usize {
    self.entries.lock().unwrap_or_else(PoisonError::into_inner).len()
  }

  /// Returns whether nothing has been read yet.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Returns the reads of one path, or `None` when it was never read.
  pub fn get(&self, logical_path: &str) -> Option<XrayReadTraceEntry> {
    self
      .entries
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(logical_path)
      .copied()
  }

  /// Returns the totals, naming at most `hottest` of the most-read paths. `paths` counts all of them.
  pub fn get_summary(&self, hottest: usize) -> XrayReadTraceSummary {
    let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);

    let mut ranked: Vec<(&String, &XrayReadTraceEntry)> = entries.iter().collect();

    // By reads, then bytes; the path breaks a tie, so reports of two runs can be compared.
    ranked.sort_by(|(first_path, first), (second_path, second)| {
      second
        .reads
        .cmp(&first.reads)
        .then_with(|| second.bytes.cmp(&first.bytes))
        .then_with(|| first_path.cmp(second_path))
    });

    XrayReadTraceSummary {
      paths: entries.len(),
      reads: entries.values().map(|entry| entry.reads).sum(),
      bytes: entries.values().map(|entry| entry.bytes).sum(),
      unique_bytes: entries.values().map(|entry| entry.size).sum(),
      hottest: ranked
        .into_iter()
        .take(hottest)
        .map(|(path, entry)| XrayReadTraceHotPath {
          path: path.clone(),
          reads: entry.reads,
          bytes: entry.bytes,
        })
        .collect(),
    }
  }
}
