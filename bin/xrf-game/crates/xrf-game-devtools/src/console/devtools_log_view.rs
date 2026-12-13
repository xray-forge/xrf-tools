use log::Level;

use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_filter::DevtoolsFilter;
use crate::console::devtools_log::DevtoolsLog;

/// Console drawer rendering of a `DevtoolsLog`: the filter row with its shortcuts and the shown rows, plus whether the
/// filter field has the keyboard.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsLogView {
  is_filtering: bool,
}

impl DevtoolsLogView {
  /// Filter shortcuts with Control while the drawer is open: lower the minimum level, toggle answers-only, and move the
  /// keyboard to or from the filter field.
  const LEVEL_KEY: egui::Key = egui::Key::L;
  const ANSWERS_KEY: egui::Key = egui::Key::O;
  const TEXT_KEY: egui::Key = egui::Key::F;

  /// Returns whether the filter field has the keyboard, so line keys (Tab, Up, Down, Enter) are not taken for the line.
  pub(crate) fn is_filtering(&self) -> bool {
    self.is_filtering
  }

  /// Returns the filter field's id.
  pub(crate) fn get_filter_id() -> egui::Id {
    egui::Id::unique("devtools_console_filter")
  }

  /// Returns the keyboard to the input line.
  pub(crate) fn stop_filtering(&mut self) {
    self.is_filtering = false;
  }

  /// Handles filter shortcuts before any field: Control+L lowers `log`'s minimum level, Control+O toggles answers-only,
  /// Control+F moves the keyboard to or from the filter field.
  pub(crate) fn take_keys(&mut self, log: &mut DevtoolsLog, ui: &mut egui::Ui) {
    let [is_level, is_answers, is_text]: [bool; 3] = [Self::LEVEL_KEY, Self::ANSWERS_KEY, Self::TEXT_KEY]
      .map(|key| ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, key)));

    if is_level {
      log.step_level();
    }

    if is_answers {
      log.switch_answers_only();
    }

    if is_text {
      self.is_filtering = !self.is_filtering;
    }
  }

  /// Draws the filter row over `log`: minimum level and kinds, each clickable like its shortcut, the text field, and a
  /// shortcut hint.
  pub(crate) fn show_filter_row(&mut self, log: &mut DevtoolsLog, ui: &mut egui::Ui) {
    let hint: egui::Color32 = ui.visuals().weak_text_color();
    let filter: DevtoolsFilter = log.get_filter().clone();

    ui.horizontal(|ui| {
      let level: String = format!("{} and up", filter.level.as_str().to_lowercase());
      let kinds: &str = if filter.is_answers_only {
        "answers only"
      } else {
        "every kind"
      };

      if ui
        .selectable_label(filter.level != Level::Info, egui::RichText::new(level).monospace())
        .clicked()
      {
        log.step_level();
      }

      if ui
        .selectable_label(filter.is_answers_only, egui::RichText::new(kinds).monospace())
        .clicked()
      {
        log.switch_answers_only();
      }

      let mut text: String = filter.text.clone();
      let field = ui.add(
        egui::TextEdit::singleline(&mut text)
          .id(Self::get_filter_id())
          .font(egui::TextStyle::Monospace)
          .hint_text("text or target")
          .desired_width(320.0),
      );

      if field.changed() {
        log.set_filter(DevtoolsFilter {
          text,
          ..log.get_filter().clone()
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

  /// Draws `log`'s shown entries in a bottom-anchored scroll `height` high, laying out only visible rows.
  pub(crate) fn show_rows(log: &DevtoolsLog, ui: &mut egui::Ui, height: f32) {
    let row_height: f32 = ui.text_style_height(&egui::TextStyle::Monospace);

    egui::ScrollArea::vertical()
      .max_height(height)
      .stick_to_bottom(true)
      .auto_shrink([false, false])
      .show_rows(ui, row_height, log.count_shown(), |ui, rows| {
        for index in rows {
          if let Some(entry) = log.get_shown(index) {
            let color: egui::Color32 = Self::get_color(ui.visuals(), &entry.kind);
            let text: egui::RichText = egui::RichText::new(DevtoolsLog::format_row(entry))
              .monospace()
              .color(color);

            ui.add(egui::Label::new(text).truncate());
          }
        }
      });
  }

  /// Returns a row colour from the style: errors and failures in the error colour, warnings in the warning colour,
  /// debug weak, entered lines strong, others as text.
  fn get_color(visuals: &egui::Visuals, kind: &DevtoolsEntryKind) -> egui::Color32 {
    match kind {
      DevtoolsEntryKind::Log {
        level: Level::Error, ..
      }
      | DevtoolsEntryKind::Failure => visuals.error_fg_color,
      DevtoolsEntryKind::Log { level: Level::Warn, .. } => visuals.warn_fg_color,
      DevtoolsEntryKind::Log {
        level: Level::Debug | Level::Trace,
        ..
      } => visuals.weak_text_color(),
      DevtoolsEntryKind::Echo { .. } => visuals.strong_text_color(),
      DevtoolsEntryKind::Log { .. } | DevtoolsEntryKind::Answer => visuals.text_color(),
    }
  }
}
