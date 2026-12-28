use super::argument_entry::ArgumentEntry;
use crate::docs::generate::reference::ArgumentReference;

/// Page of the options every command shares.
pub(super) struct SharedOptionsPage;

impl SharedOptionsPage {
  pub(super) fn render(shared: &[ArgumentReference]) -> String {
    let entries: String = shared
      .iter()
      .map(|argument| ArgumentEntry::render(argument, "##"))
      .collect();

    format!("# Shared options\n\nEvery command takes these options.\n{entries}")
  }
}
