use std::sync::Arc;

use serde::Serialize;
use xrf_editor_core::session::SessionSnapshot;
use xrf_translation::TranslationProjectDescriptor;

/// Outcome of a save whose edits are on disk.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TranslationSaveOutcome {
  /// Edits saved, with the project as it reads now, shared rather than copied.
  Saved {
    project: Arc<SessionSnapshot<TranslationProjectDescriptor>>,
  },
  /// Edits saved, but the tool closed the project while they were written.
  Stale,
}
