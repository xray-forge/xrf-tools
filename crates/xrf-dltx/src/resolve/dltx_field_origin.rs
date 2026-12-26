use std::sync::Arc;

use xrf_ltx::LtxKeyOperation;

use crate::load::dltx_item::DltxItem;

/// Origin of one resolved field: the statement that won it, as the engine keeps per item (`xr_ini.h`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DltxFieldOrigin {
  /// Lowercased base name of the winning file.
  pub file: Arc<str>,
  /// Load rank of the winning statement; negative for a mod file.
  pub depth: i32,
  /// Operation that produced the value.
  pub operation: LtxKeyOperation,
}

impl DltxFieldOrigin {
  pub(crate) fn of(item: &DltxItem) -> Self {
    Self {
      depth: item.depth,
      file: Arc::clone(&item.filename),
      operation: item.operation,
    }
  }

  /// Returns whether a mod file set this value, rather than the base tree.
  ///
  /// The engine tests the file name for a `mod_` prefix instead.
  #[cfg(test)]
  pub(crate) fn is_from_mod_file(&self) -> bool {
    use crate::discovery::dltx_discovery::DltxDiscovery;

    self.file.starts_with(DltxDiscovery::MOD_PREFIX)
  }
}
