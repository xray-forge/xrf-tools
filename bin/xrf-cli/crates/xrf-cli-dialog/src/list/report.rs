use serde::Serialize;
use xrf_dialog::DialogFinding;

use crate::list::dialog_list_entry::DialogListEntry;
use crate::list::dialog_list_profile::DialogListProfile;

/// Report of `dialog list`: the dialogs a tree holds, or those an NPC of one profile offers the actor.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogListReport {
  /// Language of the captions.
  language: Option<String>,
  /// Profile the list is limited to, if any.
  profile: Option<DialogListProfile>,
  dialogs: Vec<DialogListEntry>,
  /// Findings from opening the tree, and offered dialogs no file declares.
  findings: Vec<DialogFinding>,
}

impl DialogListReport {
  pub(crate) fn new(
    language: Option<String>,
    profile: Option<DialogListProfile>,
    dialogs: Vec<DialogListEntry>,
    findings: Vec<DialogFinding>,
  ) -> Self {
    Self {
      language,
      profile,
      dialogs,
      findings,
    }
  }

  pub(crate) fn profile(&self) -> Option<&DialogListProfile> {
    self.profile.as_ref()
  }

  pub(crate) fn dialogs(&self) -> &[DialogListEntry] {
    &self.dialogs
  }

  pub(crate) fn findings(&self) -> &[DialogFinding] {
    &self.findings
  }
}
