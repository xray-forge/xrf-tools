use std::collections::VecDeque;
use std::fmt::Write;

use log::Level;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_entry_kind::DeveloperEntryKind;
use crate::console::developer_filter::DeveloperFilter;

/// What the console's drawer shows above its field: its last entries (log records, lines entered and their answers) in
/// a ring, the oldest let go first, the filter choosing which show, and the row the filter is set from.
///
/// Which entries show is kept as their ids, worked out for each entry as it comes and again only when the filter
/// changes, and the drawer lays out only the rows in view, so a full ring costs a build what a screenful does.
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
  /// Whether the filter's text field has the keyboard rather than the line being typed.
  is_filtering: bool,
}

impl DeveloperLog {
  /// How many entries it holds, the oldest let go first.
  pub const ENTRIES: usize = 5_000;

  /// The keys that set the filter while the drawer is open, with Control: the minimum level a step down, the lines
  /// entered and their answers alone or every kind, and the filter's text field taking the keyboard or giving it back.
  const LEVEL_KEY: egui::Key = egui::Key::L;
  const ANSWERS_KEY: egui::Key = egui::Key::O;
  const TEXT_KEY: egui::Key = egui::Key::F;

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

  /// Whether the filter's text field has the keyboard, so the line's own keys (Tab, Up, Down, Enter) are not taken for
  /// the line.
  pub(crate) fn is_filtering(&self) -> bool {
    self.is_filtering
  }

  /// Gives the keyboard back to the line being typed.
  pub(crate) fn stop_filtering(&mut self) {
    self.is_filtering = false;
  }

  /// Takes the filter's keys before any field sees them: Control and L steps the minimum level down, Control and O
  /// switches between every kind and the answers alone, Control and F moves the keyboard to the filter's text or back.
  pub(crate) fn take_keys(&mut self, ui: &mut egui::Ui) {
    let [is_level, is_answers, is_text]: [bool; 3] = [Self::LEVEL_KEY, Self::ANSWERS_KEY, Self::TEXT_KEY]
      .map(|key| ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, key)));

    if is_level {
      self.step_level();
    }

    if is_answers {
      self.switch_answers_only();
    }

    if is_text {
      self.is_filtering = !self.is_filtering;
    }
  }

  /// The filter's one row: the minimum level and the kinds shown, each switched by a click as by its key, the text
  /// field, and the keys as a hint.
  pub(crate) fn show_filter_row(&mut self, ui: &mut egui::Ui) {
    let hint: egui::Color32 = ui.visuals().weak_text_color();

    ui.horizontal(|ui| {
      let level: String = format!("{} and up", self.filter.level.as_str().to_lowercase());
      let kinds: &str = if self.filter.is_answers_only {
        "answers only"
      } else {
        "every kind"
      };

      if ui
        .selectable_label(self.filter.level != Level::Info, egui::RichText::new(level).monospace())
        .clicked()
      {
        self.step_level();
      }

      if ui
        .selectable_label(self.filter.is_answers_only, egui::RichText::new(kinds).monospace())
        .clicked()
      {
        self.switch_answers_only();
      }

      let mut text: String = self.filter.text.clone();
      let field = ui.add(
        egui::TextEdit::singleline(&mut text)
          .font(egui::TextStyle::Monospace)
          .hint_text("text or target")
          .desired_width(320.0),
      );

      if field.changed() {
        self.set_filter(DeveloperFilter {
          text,
          ..self.filter.clone()
        });
      }

      if field.clicked() {
        self.is_filtering = true;
      }

      if self.is_filtering {
        // Enter gives the keyboard back to the line, the filter kept.
        if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
          self.is_filtering = false;
        } else {
          field.request_focus();
        }
      }

      ui.label(
        egui::RichText::new("Ctrl+L level · Ctrl+O answers · Ctrl+F filter")
          .monospace()
          .color(hint),
      );
    });
  }

  /// Lays out the entries that show in a scroll held to the bottom, `height` high, only the rows in view.
  pub(crate) fn show_rows(&self, ui: &mut egui::Ui, height: f32) {
    let row_height: f32 = ui.text_style_height(&egui::TextStyle::Monospace);

    egui::ScrollArea::vertical()
      .max_height(height)
      .stick_to_bottom(true)
      .auto_shrink([false, false])
      .show_rows(ui, row_height, self.count_shown(), |ui, rows| {
        for index in rows {
          if let Some(entry) = self.get_shown(index) {
            let color: egui::Color32 = Self::get_color(ui.visuals(), &entry.kind);
            let text: egui::RichText = egui::RichText::new(Self::format_row(entry)).monospace().color(color);

            ui.add(egui::Label::new(text).truncate());
          }
        }
      });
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
  fn format_row(entry: &DeveloperEntry) -> String {
    let mut text: String = String::new();

    Self::write_row(entry, &mut text);

    text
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

  /// A row's colour, the style's own: errors and failures in its error colour, warnings in its warning colour, debug
  /// records weak, a line entered strong, the rest as text.
  fn get_color(visuals: &egui::Visuals, kind: &DeveloperEntryKind) -> egui::Color32 {
    match kind {
      DeveloperEntryKind::Log {
        level: Level::Error, ..
      }
      | DeveloperEntryKind::Failure => visuals.error_fg_color,
      DeveloperEntryKind::Log { level: Level::Warn, .. } => visuals.warn_fg_color,
      DeveloperEntryKind::Log {
        level: Level::Debug | Level::Trace,
        ..
      } => visuals.weak_text_color(),
      DeveloperEntryKind::Echo => visuals.strong_text_color(),
      DeveloperEntryKind::Log { .. } | DeveloperEntryKind::Answer => visuals.text_color(),
    }
  }

  fn step_level(&mut self) {
    let mut filter: DeveloperFilter = self.filter.clone();

    filter.step_level();
    self.set_filter(filter);
  }

  fn switch_answers_only(&mut self) {
    self.set_filter(DeveloperFilter {
      is_answers_only: !self.filter.is_answers_only,
      ..self.filter.clone()
    });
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
