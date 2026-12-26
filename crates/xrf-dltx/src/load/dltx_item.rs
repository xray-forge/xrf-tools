use std::sync::Arc;

use xrf_ltx::LtxKeyOperation;

/// Field line as the engine records it, with everything needed to rank it against another.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DltxItem {
  /// Field name with its case as authored; the engine never lowercases keys.
  pub key: Arc<str>,
  /// Value as authored, or `None` for a bare key or a deletion, whose value the engine discards (`Xr_ini.cpp`).
  pub value: Option<Arc<str>>,
  pub operation: LtxKeyOperation,
  /// Lowercased base name of the file it came from, as the engine keeps it.
  pub filename: Arc<str>,
  /// Load rank, where lower wins: 0 for the base root, one more per include level, 200 less per mod file.
  pub depth: i32,
  /// Position in its section, breaking ties at equal depth: the higher wins for a field, and list operations apply in
  /// ascending order (`Xr_ini.cpp`).
  pub insertion_index: u32,
}

impl DltxItem {
  /// Returns the value of a resolved field, treating a bare key as empty.
  pub(crate) fn to_resolved_value(&self, empty: &Arc<str>) -> Arc<str> {
    self.value.clone().unwrap_or_else(|| Arc::clone(empty))
  }
}
