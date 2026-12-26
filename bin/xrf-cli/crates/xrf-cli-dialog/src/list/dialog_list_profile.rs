use serde::Serialize;

/// Profile the list is limited to.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogListProfile {
  pub id: String,
  /// Specific characters the profile resolves to: the pinned one, or every one it may pick by class.
  pub characters: Vec<String>,
}
