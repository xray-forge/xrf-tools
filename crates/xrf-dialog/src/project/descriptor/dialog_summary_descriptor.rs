use serde::{Deserialize, Serialize};

use crate::conversation::dialog::Dialog;

/// Entry of the project index for one dialog; [`DialogDescriptor`](crate::DialogDescriptor) holds the whole dialog.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogSummaryDescriptor {
  pub id: String,
  pub phrases: usize,
  pub priority: Option<i32>,
}

impl From<&Dialog> for DialogSummaryDescriptor {
  fn from(dialog: &Dialog) -> Self {
    Self {
      id: dialog.get_id().to_owned(),
      phrases: dialog.get_phrases().len(),
      priority: dialog.get_priority(),
    }
  }
}
