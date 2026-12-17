use serde::Serialize;

/// An item left without a picture, and why.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct SkippedItem {
  pub section: String,
  pub reason: String,
}
