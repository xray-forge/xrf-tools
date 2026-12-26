use serde::Serialize;

/// Item left without a picture, and the reason.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SkippedItem {
  pub section: String,
  pub reason: String,
}
