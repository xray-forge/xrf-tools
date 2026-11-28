use log::Level;

use crate::console::developer_entry_kind::DeveloperEntryKind;
use crate::console::developer_filter::DeveloperFilter;
use crate::console::developer_log::DeveloperLog;

/// How the console's drawer draws a `DeveloperLog`: the filter's row with its keys, and the rows that show; and whether
/// the filter's text field has the keyboard rather than the line being typed.
#[derive(Debug, Default)]
pub(crate) struct DeveloperLogView {
  is_filtering: bool,
}

impl DeveloperLogView {
  /// The keys that set the filter while the drawer is open, with Control: the minimum level a step down, the lines
  /// entered and their answers alone or every kind, and the filter's text field taking the keyboard or giving it back.
  const LEVEL_KEY: egui::Key = egui::Key::L;
  const ANSWERS_KEY: egui::Key = egui::Key::O;
  const TEXT_KEY: egui::Key = egui::Key::F;

  /// Whether the filter's text field has the keyboard, so the line's own keys (Tab, Up, Down, Enter) are not taken for
  /// the line.
  pub(crate) fn is_filtering(&self) -> bool {
    self.is_filtering
  }

  /// The id of the filter's text field, so the drawer knows the keyboard there is its own.
  pub(crate) fn get_filter_id() -> egui::Id {
    egui::Id::unique("developer_console_filter")
  }

  /// Gives the keyboard back to the line being typed.
  pub(crate) fn stop_filtering(&mut self) {
    self.is_filtering = false;
  }

  /// Takes the filter's keys before any field sees them: Control and L steps `log`'s minimum level down, Control and O
  /// switches between every kind and the answers alone, Control and F moves the keyboard to the filter's text or back.
  pub(crate) fn take_keys(&mut self, log: &mut DeveloperLog, ui: &mut egui::Ui) {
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

  /// The filter's one row over `log`: the minimum level and the kinds shown, each switched by a click as by its key,
  /// the text field, and the keys as a hint.
  pub(crate) fn show_filter_row(&mut self, log: &mut DeveloperLog, ui: &mut egui::Ui) {
    let hint: egui::Color32 = ui.visuals().weak_text_color();
    let filter: DeveloperFilter = log.get_filter().clone();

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
        log.set_filter(DeveloperFilter {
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

  /// Lays out the entries of `log` that show in a scroll held to the bottom, `height` high, only the rows in view.
  pub(crate) fn show_rows(log: &DeveloperLog, ui: &mut egui::Ui, height: f32) {
    let row_height: f32 = ui.text_style_height(&egui::TextStyle::Monospace);

    egui::ScrollArea::vertical()
      .max_height(height)
      .stick_to_bottom(true)
      .auto_shrink([false, false])
      .show_rows(ui, row_height, log.count_shown(), |ui, rows| {
        for index in rows {
          if let Some(entry) = log.get_shown(index) {
            let color: egui::Color32 = Self::get_color(ui.visuals(), &entry.kind);
            let text: egui::RichText = egui::RichText::new(DeveloperLog::format_row(entry))
              .monospace()
              .color(color);

            ui.add(egui::Label::new(text).truncate());
          }
        }
      });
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
}
