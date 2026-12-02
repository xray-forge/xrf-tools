use std::sync::Arc;

use crate::search::{XrayLookupScope, XraySearchPath};

/// The scopes a search searches, in its order: its search paths without their labels, which name nothing a lookup
/// reads.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct XraySearchKey(Arc<[XrayLookupScope]>);

impl XraySearchKey {
  /// The key of a search made of `search_paths`.
  pub fn of(search_paths: &[XraySearchPath]) -> Self {
    Self(
      search_paths
        .iter()
        .map(|search_path| search_path.get_scope().clone())
        .collect(),
    )
  }

  /// The scopes in search order.
  pub fn get_scopes(&self) -> &[XrayLookupScope] {
    &self.0
  }
}
