use serde::{Deserialize, Serialize};

/// Decision of the page when the user leaves a document or closes the window.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LeaveDecision {
  /// Leaving was refused while an operation runs.
  RefusedWhileBusy,
  /// Leaving or closing was ignored while an earlier request waits for an answer.
  IgnoredWhilePending,
  /// The user was asked about unsaved edits before leaving.
  AskedAboutUnsaved,
  /// The document was left, with nothing unsaved or with the user's consent.
  Left,
  /// The window was requested to close.
  ExitAsked,
  /// The user was asked before closing while an operation runs.
  AskedAboutRunningWork,
  /// The user chose to close the window while an operation runs.
  ExitedWhileBusy,
  /// The user chose to stay with unsaved edits.
  KeptOpen,
  /// The user chose to keep the window open while an operation runs.
  KeptOpenWhileBusy,
  /// Staying was refused while edits were being saved before leaving.
  StayRefusedWhileSaving,
  /// Discarding was refused while an operation runs.
  DiscardRefusedWhileBusy,
  /// Unsaved edits were discarded before leaving.
  Discarded,
  /// Saving before leaving was refused: nothing to save, no leave waiting, or an operation running.
  SaveRefused,
  /// Edits are being saved before leaving.
  Saving,
  /// Edits were saved and the document was left.
  Saved,
  /// The save wrote nothing, so the page stayed.
  SaveNotWritten,
  /// The save failed, so the page stayed.
  SaveFailed,
}

impl LeaveDecision {
  /// Returns the decision's text in the log.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::RefusedWhileBusy => "refused leaving while an operation runs",
      Self::IgnoredWhilePending => "ignored a request while another waits for an answer",
      Self::AskedAboutUnsaved => "asked before leaving unsaved edits",
      Self::Left => "left what was open",
      Self::ExitAsked => "the window asked to close",
      Self::AskedAboutRunningWork => "asked before closing while an operation runs",
      Self::ExitedWhileBusy => "closing anyway while an operation runs",
      Self::KeptOpen => "kept open with unsaved edits",
      Self::KeptOpenWhileBusy => "kept the window open while an operation runs",
      Self::StayRefusedWhileSaving => "refused staying while saving before leaving",
      Self::DiscardRefusedWhileBusy => "refused discarding while an operation runs",
      Self::Discarded => "discarding unsaved edits",
      Self::SaveRefused => "refused saving before leaving",
      Self::Saving => "saving before leaving",
      Self::Saved => "saved, then leaving",
      Self::SaveNotWritten => "save wrote nothing, staying",
      Self::SaveFailed => "save failed, staying",
    }
  }
}
