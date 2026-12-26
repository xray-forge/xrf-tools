use serde::Serialize;
use xrf_ltx_inspect::LtxDeclarationSearch;

/// Report of `ltx find`: the query, every statement matching it, and the configs that could not be read.
///
/// Statements are authored text; `ltx inspect` reports resolved values.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LtxFindReport<'a> {
  /// Name of the dialect the project was opened with.
  dialect: &'a str,
  #[serde(flatten)]
  search: &'a LtxDeclarationSearch,
}

impl<'a> LtxFindReport<'a> {
  pub(crate) fn new(dialect: &'a str, search: &'a LtxDeclarationSearch) -> Self {
    Self { dialect, search }
  }
}
