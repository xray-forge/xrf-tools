use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_log::DevtoolsLog;
use crate::console::devtools_log_scroll::DevtoolsLogScroll;
use crate::console::devtools_log_view::DevtoolsLogView;
use crate::console::line::devtools_line_editor::DevtoolsLineEditor;
use crate::console::line::devtools_line_key::DevtoolsLineKey;
use crate::console::line::devtools_line_view::DevtoolsLineView;
use crate::console::line::devtools_suggestion::DevtoolsSuggestion;
use crate::console::line::devtools_suggestion_popup::DevtoolsSuggestionPopup;

/// Console drawer: a filtered log of records, entered lines and answers (`DevtoolsLog`, drawn by `DevtoolsLogView`)
/// over the line typed into (`DevtoolsLineEditor`, drawn by `DevtoolsLineView`), which keeps the keyboard while the
/// drawer is open.
///
/// It runs nothing itself: between builds the game takes the lines entered (`take_entered`), the one to complete
/// (`take_completing`, answered by `complete`) and the one typed (`take_typed`, answered by `suggest`).
#[derive(Debug, Default)]
pub struct DevtoolsConsole {
  log: DevtoolsLog,
  /// Log drawing state, including whether the filter field has the keyboard.
  log_view: DevtoolsLogView,
  line: DevtoolsLineEditor,
  /// Whether the drawer opened since the last draw, its line taking the keyboard from whatever has it.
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

  /// Takes the line Tab asked completed, if any.
  pub fn take_completing(&mut self) -> Option<String> {
    self.line.take_completing()
  }

  /// Shows `suggestions` for the typed line with none picked; empty hides them.
  pub fn suggest(&mut self, suggestions: Vec<DevtoolsSuggestion>) {
    self.line.suggest(suggestions);
  }

  /// Takes `line` as the completion Tab asked for; one that adds nothing moves on to the suggestions.
  pub fn complete(&mut self, line: String) {
    self.line.complete(line);
  }

  /// Hides the suggestions, putting back the line as typed. Returns whether any showed.
  pub fn dismiss(&mut self) -> bool {
    self.line.dismiss()
  }

  /// Gives the keyboard to the line as the drawer opens, whatever had it.
  pub(crate) fn open(&mut self) {
    self.is_opened = true;
  }

  /// Returns the keyboard to the line on close, so it reopens there.
  pub(crate) fn close(&mut self) {
    self.log_view.stop_filtering();
  }

  /// Draws the filter row, the bottom-anchored log, the line and any suggestions above it, returning the popup's rect
  /// when shown.
  pub(crate) fn show(&mut self, ui: &mut egui::Ui) -> Option<egui::Rect> {
    let is_typing_elsewhere: bool = !std::mem::take(&mut self.is_opened) && Self::is_typing_elsewhere(ui);

    // egui reads the arrows and Tab as moves of the keyboard to another control before any is drawn. Neither field of
    // the drawer lets the keyboard go by them.
    if !is_typing_elsewhere {
      ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }

    // Both sets of keys go before the fields, so neither types them; the line's only while it has the keyboard.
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

    // The answer comes at the log's end.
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

  /// Shows the line's suggestions above `field`, going on from one clicked, and returns the popup's rect when shown.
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
  /// click, and egui releases it when the field stops drawing, so the line reclaims it then.
  fn is_typing_elsewhere(ui: &egui::Ui) -> bool {
    ui.memory(|memory| {
      memory
        .focused()
        .is_some_and(|id| id != DevtoolsLineView::get_id() && id != DevtoolsLogView::get_filter_id())
    })
  }
}
