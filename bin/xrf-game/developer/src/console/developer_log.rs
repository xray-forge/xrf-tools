use std::collections::VecDeque;
use std::fmt::Write;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_entry_kind::DeveloperEntryKind;
use crate::console::developer_filter::DeveloperFilter;

/// What the console's drawer shows above its field: its last entries (log records, lines entered and their answers) in
/// a ring, the oldest let go first, and the filter choosing which show. It holds no drawing, which is
/// `DeveloperLogView`'s, so what it holds and what a copy takes are read without a user interface.
///
/// Which entries show is kept as their ids, worked out for each entry as it comes and again only when the filter
/// changes, and the view lays out only the rows in view, so a full ring costs a build what a screenful does.
#[derive(Debug, Default)]
pub struct DeveloperLog {
  entries: VecDeque<DeveloperEntry>,
  /// The id the next entry takes; the oldest held has this less the number held.
  next: u64,
  filter: DeveloperFilter,
  /// The filter's text in lower case, as entries are weighed against it.
  lower_text: String,
  /// The ids of the entries that show, oldest first.
  shown: VecDeque<u64>,
}

impl DeveloperLog {
  /// How many entries it holds, the oldest let go first.
  pub const ENTRIES: usize = 5_000;

  /// Adds `entry` at the bottom, a row a line of its text, each of its kind.
  pub fn push(&mut self, entry: DeveloperEntry) {
    let DeveloperEntry { kind, text } = entry;

    for line in text.split('\n') {
      self.push_row(DeveloperEntry {
        kind: kind.clone(),
        text: line.trim_end_matches('\r').to_owned(),
      });
    }
  }

  pub fn get_filter(&self) -> &DeveloperFilter {
    &self.filter
  }

  /// Shows what `filter` lets through from now, the entries held weighed again.
  pub fn set_filter(&mut self, filter: DeveloperFilter) {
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

  /// How many entries show.
  pub fn count_shown(&self) -> usize {
    self.shown.len()
  }

  /// The entry that shows at `index`, oldest first.
  pub fn get_shown(&self, index: usize) -> Option<&DeveloperEntry> {
    let id: u64 = *self.shown.get(index)?;

    self.entries.get(usize::try_from(id - self.get_first_id()).ok()?)
  }

  /// Every row that shows, all of them and not only those in view, as the drawer writes them, a line each: what a copy
  /// with no field's selection puts on the clipboard. Made only when asked, in one string.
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

  /// A row as the drawer writes it: a record after its level, as the log does; a line entered after `>`.
  pub(crate) fn format_row(entry: &DeveloperEntry) -> String {
    let mut text: String = String::new();

    Self::write_row(entry, &mut text);

    text
  }

  /// Steps the filter's minimum level down one, from debug back to errors alone.
  pub(crate) fn step_level(&mut self) {
    let mut filter: DeveloperFilter = self.filter.clone();

    filter.step_level();
    self.set_filter(filter);
  }

  /// Switches the filter between every kind and the lines entered with their answers alone.
  pub(crate) fn switch_answers_only(&mut self) {
    self.set_filter(DeveloperFilter {
      is_answers_only: !self.filter.is_answers_only,
      ..self.filter.clone()
    });
  }

  /// Writes the row `entry` as `format_row` makes it to the end of `text`.
  fn write_row(entry: &DeveloperEntry, text: &mut String) {
    match &entry.kind {
      DeveloperEntryKind::Log { level, .. } => {
        // Writing to a string cannot fail.
        let _ = write!(text, "{level:<5} {}", entry.text);
      }
      DeveloperEntryKind::Echo => {
        text.push_str("> ");
        text.push_str(&entry.text);
      }
      DeveloperEntryKind::Answer | DeveloperEntryKind::Failure => text.push_str(&entry.text),
    }
  }

  /// The id of the oldest entry held.
  fn get_first_id(&self) -> u64 {
    self.next - self.entries.len() as u64
  }

  /// Adds one row, letting the oldest go where the ring is full, and notes whether it shows.
  fn push_row(&mut self, entry: DeveloperEntry) {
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
