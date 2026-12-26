use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;
use xrf_ltx_inspect::LtxDeclarationQuery;

/// Search for where the open project writes a section, field or value; an empty criterion counts as not given.
///
/// Whether section names ignore case comes from the project's dialect.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsFindDeclarationsRequest {
  /// Open project to search; a closed one is refused.
  pub session_id: SessionId,
  /// Section name without brackets or operation prefix.
  pub section: Option<String>,
  /// Field name without operation prefix.
  pub field: Option<String>,
  /// Text a written value must contain.
  pub value: Option<String>,
}

impl ConfigsFindDeclarationsRequest {
  /// Returns the declaration query, or `None` when every criterion is empty.
  pub(crate) fn get_query(&self) -> Option<LtxDeclarationQuery> {
    let given = |criterion: &Option<String>| criterion.clone().filter(|it| !it.is_empty());
    let query: LtxDeclarationQuery = LtxDeclarationQuery {
      section: given(&self.section),
      field: given(&self.field),
      value: given(&self.value),
      ..LtxDeclarationQuery::default()
    };

    (query.section.is_some() || query.field.is_some() || query.value.is_some()).then_some(query)
  }
}
