use std::collections::VecDeque;
use std::fmt::Write;

use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_filter::DevtoolsFilter;

/// Console log data: a ring of recent entries (records, entered lines and answers), oldest dropped first, and the
/// filter. Drawing belongs to `DevtoolsLogView`, so contents and copies are readable without a UI. Shown entry ids are
/// updated per new entry and recomputed only on filter changes, and the view lays out only visible rows, so a full ring
/// costs a screenful per build.
#[derive(Debug, Default)]
pub struct DevtoolsLog {
  entries: VecDeque<DevtoolsEntry>,
  /// Id of the next entry; the oldest held is this minus the count.
  next: u64,
  filter: DevtoolsFilter,
  /// Lowercased filter text.
  lower_text: String,
  /// Ids of shown entries, oldest first.
  shown: VecDeque<u64>,
}

impl DevtoolsLog {
  /// Ring capacity in entries.
  pub const ENTRIES: usize = 5_000;

  /// Appends `entry`, one row per line of its text, each of its kind.
  pub fn push(&mut self, entry: DevtoolsEntry) {
    let DevtoolsEntry { kind, text } = entry;

    for line in text.split('\n') {
      self.push_row(DevtoolsEntry {
        kind: kind.clone(),
        text: line.trim_end_matches('\r').to_owned(),
      });
    }
  }

  pub fn get_filter(&self) -> &DevtoolsFilter {
    &self.filter
  }

  /// Applies `filter`, re-evaluating the held entries.
  pub fn set_filter(&mut self, filter: DevtoolsFilter) {
    self.filter = filter;
    self.lower_text = self.filter.get_lower_text();

    let first: u64 = self.get_first_id();
    let shown: VecDeque<u64> = self
      .entries
      .iter()
      .zip(first..)
      .filter(|(entry, _)| self.filter.shows(entry, &self.lower_text))
      .map(|(_, id)| id)
      .collect();

    self.shown = shown;
  }

  /// Returns the number of shown entries.
  pub fn count_shown(&self) -> usize {
    self.shown.len()
  }

  /// Returns shown entry `index`, oldest first.
  pub fn get_shown(&self, index: usize) -> Option<&DevtoolsEntry> {
    let id: u64 = *self.shown.get(index)?;

    self.entries.get(usize::try_from(id - self.get_first_id()).ok()?)
  }

  /// Formats every shown row, not only visible ones, one per line, as a copy without a field selection puts on the
  /// clipboard. Built only on request.
  pub fn format_shown(&self) -> String {
    let mut text: String = String::new();

    for index in 0..self.count_shown() {
      if let Some(entry) = self.get_shown(index) {
        if index > 0 {
          text.push('\n');
        }

        Self::write_row(entry, &mut text);
      }
    }

    text
  }

  /// Formats a row as the drawer shows it: records after their level, entered lines after `>`.
  pub(crate) fn format_row(entry: &DevtoolsEntry) -> String {
    let mut text: String = String::new();

    Self::write_row(entry, &mut text);

    text
  }

  /// Lowers the filter's minimum level one step, wrapping from debug to error.
  pub(crate) fn step_level(&mut self) {
    let mut filter: DevtoolsFilter = self.filter.clone();

    filter.step_level();
    self.set_filter(filter);
  }

  /// Toggles the filter between all kinds and only entered lines with answers.
  pub(crate) fn switch_answers_only(&mut self) {
    self.set_filter(DevtoolsFilter {
      is_answers_only: !self.filter.is_answers_only,
      ..self.filter.clone()
    });
  }

  /// Appends `entry`'s formatted row to `text`.
  fn write_row(entry: &DevtoolsEntry, text: &mut String) {
    match &entry.kind {
      DevtoolsEntryKind::Log { level, .. } => {
        // Writing to a string cannot fail.
        let _ = write!(text, "{level:<5} {}", entry.text);
      }
      DevtoolsEntryKind::Echo { by } => {
        if let Some(by) = by {
          text.push_str(by);
        }

        text.push_str("> ");
        text.push_str(&entry.text);
      }
      DevtoolsEntryKind::Answer | DevtoolsEntryKind::Failure => text.push_str(&entry.text),
    }
  }

  /// Returns the oldest held entry id.
  fn get_first_id(&self) -> u64 {
    self.next - self.entries.len() as u64
  }

  /// Appends one row, dropping the oldest when full, and records whether it shows.
  fn push_row(&mut self, entry: DevtoolsEntry) {
    if self.entries.len() == Self::ENTRIES {
      let gone: u64 = self.get_first_id();

      self.entries.pop_front();
      self.shown.pop_front_if(|id| *id == gone);
    }

    if self.filter.shows(&entry, &self.lower_text) {
      self.shown.push_back(self.next);
    }

    self.entries.push_back(entry);
    self.next += 1;
  }
}
