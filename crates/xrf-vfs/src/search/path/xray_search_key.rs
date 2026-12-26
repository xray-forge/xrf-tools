use std::sync::Arc;

use crate::search::{XrayLookupScope, XraySearchPath};

/// Scopes of a search in search order. Labels are left out, because they do not affect a lookup.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct XraySearchKey(Arc<[XrayLookupScope]>);

impl XraySearchKey {
  /// Creates the key of a search over `search_paths`.
  pub fn of(search_paths: &[XraySearchPath]) -> Self {
    Self(
      search_paths
        .iter()
        .map(|search_path| search_path.get_scope().clone())
        .collect(),
    )
  }

  /// Returns the scopes in search order.
  pub fn get_scopes(&self) -> &[XrayLookupScope] {
    &self.0
  }
}
