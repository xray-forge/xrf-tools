use serde::Serialize;
use xrf_ltx_inspect::LtxDeclarationSearch;

/// Result of a declaration search over the open project, cut to the first `MAXIMUM_DECLARATIONS` in project order.
///
/// A common field or an empty value matches hundreds of thousands of statements on a modded installation; a narrower
/// query shows the rest.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigsDeclarationSearch {
  /// Search result with its declarations cut to the first ones in project order.
  pub search: LtxDeclarationSearch,
  /// Number of matching declarations before the cut.
  pub total: usize,
}

impl ConfigsDeclarationSearch {
  /// Most declarations in one result.
  pub const MAXIMUM_DECLARATIONS: usize = 500;

  /// Cuts `search` to `MAXIMUM_DECLARATIONS`, keeping the full count.
  pub fn new(mut search: LtxDeclarationSearch) -> Self {
    let total: usize = search.declarations.len();

    search.declarations.truncate(Self::MAXIMUM_DECLARATIONS);

    Self { search, total }
  }
}
