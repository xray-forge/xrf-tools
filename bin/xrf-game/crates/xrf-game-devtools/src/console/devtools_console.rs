use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_log::DevtoolsLog;
use crate::console::devtools_log_scroll::DevtoolsLogScroll;
use crate::console::devtools_log_view::DevtoolsLogView;
use crate::console::line::devtools_line_editor::DevtoolsLineEditor;
use crate::console::line::devtools_line_key::DevtoolsLineKey;
use crate::console::line::devtools_line_view::DevtoolsLineView;
use crate::console::line::devtools_suggestion::DevtoolsSuggestion;
use crate::console::line::devtools_suggestion_popup::DevtoolsSuggestionPopup;

/// Console drawer: a filtered log (`DevtoolsLog`) over the typed line (`DevtoolsLineEditor`), which keeps the keyboard
/// while the drawer is open.
///
/// It runs nothing itself. Between builds the game takes the entered lines (`take_entered`), the line to complete
/// (`take_completing`, answered by `complete`) and the typed line (`take_typed`, answered by `suggest`).
#[derive(Debug, Default)]
pub struct DevtoolsConsole {
  log: DevtoolsLog,
  /// Log drawing state, including whether the filter field has the keyboard.
  log_view: DevtoolsLogView,
  line: DevtoolsLineEditor,
  /// Whether the drawer opened since the last draw, so that its line takes the keyboard.
  is_opened: bool,
}

impl DevtoolsConsole {
  /// Appends `entry` to the log.
  pub fn push(&mut self, entry: DevtoolsEntry) {
    self.log.push(entry);
  }

  /// Returns the log and its filter.
  pub fn get_log(&self) -> &DevtoolsLog {
    &self.log
  }

  /// Takes the lines entered since the last take, in order.
  pub fn take_entered(&mut self) -> Vec<String> {
    self.line.take_entered()
  }

  /// Takes the typed line if it changed since the last take.
  pub fn take_typed(&mut self) -> Option<String> {
    self.line.take_typed()
  }

  /// Takes the line that Tab requested a completion of, if any.
  pub fn take_completing(&mut self) -> Option<String> {
    self.line.take_completing()
  }

  /// Shows `suggestions` for the typed line with none picked; empty hides them.
  pub fn suggest(&mut self, suggestions: Vec<DevtoolsSuggestion>) {
    self.line.suggest(suggestions);
  }

  /// Replaces the line by `line`, the completion that Tab requested. One that adds nothing moves on to the suggestions.
  pub fn complete(&mut self, line: String) {
    self.line.complete(line);
  }

  /// Hides the suggestions and puts back the line as typed. Returns whether any showed.
  pub fn dismiss(&mut self) -> bool {
    self.line.dismiss()
  }

  /// Gives the keyboard to the line as the drawer opens, even when another control has it.
  pub(crate) fn open(&mut self) {
    self.is_opened = true;
  }

  /// Returns the keyboard to the line on close, so it reopens there.
  pub(crate) fn close(&mut self) {
    self.log_view.stop_filtering();
  }

  /// Draws the filter row, the log anchored to its bottom, the line and its suggestions. Returns the popup's rect when
  /// shown.
  pub(crate) fn show(&mut self, ui: &mut egui::Ui) -> Option<egui::Rect> {
    let is_typing_elsewhere: bool = !std::mem::take(&mut self.is_opened) && Self::is_typing_elsewhere(ui);

    // egui reads the arrows and Tab as moving the keyboard to another control before any is drawn; the drawer's fields
    // keep the keyboard instead.
    if !is_typing_elsewhere {
      ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }

    // Taken before the fields are drawn, so that neither types them. The line's keys count only while it has the
    // keyboard.
    self.log_view.take_keys(&mut self.log, ui);

    let keys: Vec<DevtoolsLineKey> = if self.log_view.is_filtering() || is_typing_elsewhere {
      Vec::new()
    } else {
      DevtoolsLineKey::take(ui)
    };

    self.log_view.show_filter_row(&mut self.log, ui);
    self
      .log_view
      .show_rows(&self.log, ui, ui.available_height() - DevtoolsLineView::get_height(ui));

    let field: egui::Response = DevtoolsLineView::show(ui, &mut self.line, keys);

    // The answer appears at the log's end.
    if self.line.has_entered() {
      self.log_view.scroll(DevtoolsLogScroll::Bottom);
    }

    if field.clicked() {
      self.log_view.stop_filtering();
    }

    if !self.log_view.is_filtering() && !is_typing_elsewhere {
      field.request_focus();
    }

    self.show_suggestions(ui.ctx(), field.rect)
  }

  /// Shows the line's suggestions above `field` and accepts a clicked one. Returns the popup's rect when shown.
  fn show_suggestions(&mut self, context: &egui::Context, field: egui::Rect) -> Option<egui::Rect> {
    let popup: DevtoolsSuggestionPopup<'_> = DevtoolsSuggestionPopup {
      suggestions: self.line.get_suggestions(),
      picked: self.line.get_picked(),
    };
    let shown: egui::InnerResponse<Option<usize>> = popup.show(context, field)?;

    if let Some(clicked) = shown.inner {
      self.line.accept(clicked);
    }

    Some(shown.response.rect)
  }

  /// Returns whether a field outside the drawer, such as a panel's, has the keyboard. Only text fields take focus on
  /// click, and egui releases it when the field stops drawing, so the line then takes it back.
  fn is_typing_elsewhere(ui: &egui::Ui) -> bool {
    ui.memory(|memory| {
      memory
        .focused()
        .is_some_and(|id| id != DevtoolsLineView::get_id() && id != DevtoolsLogView::get_filter_id())
    })
  }
}
