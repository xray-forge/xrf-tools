use std::collections::VecDeque;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_log::DeveloperLog;
use crate::console::developer_log_view::DeveloperLogView;
use crate::console::developer_suggestion::DeveloperSuggestion;

/// Console drawer: a filtered log of records, entered lines and answers (`DeveloperLog`, drawn by `DeveloperLogView`),
/// the input field, and entered lines for the game to run (`take_entered`). Typing is reported (`take_typed`) and the
/// game replies with suggestions (`suggest`) in a popup. Up and Down move through suggestions, or through history when
/// none show; Tab takes the picked suggestion or requests completion (`take_completing`, answered by `complete`).
#[derive(Debug, Default)]
pub struct DeveloperConsole {
  log: DeveloperLog,
  /// Log drawing state, including whether the filter field has the keyboard.
  log_view: DeveloperLogView,
  input: String,
  entered: Vec<String>,
  /// Entered lines, oldest first, without immediate repeats.
  history: VecDeque<String>,
  /// History entry shown in the field; `None` while showing the typed line.
  browsed: Option<usize>,
  /// Latest suggestions from the game.
  suggestions: Vec<DeveloperSuggestion>,
  /// Picked suggestion; `None` until Up or Down picks one.
  picked: Option<usize>,
  /// Whether the line changed since last reported.
  is_typed: bool,
  /// Line Tab requested to complete, not yet taken.
  completing: Option<String>,
  /// Whether to move the cursor to the end on the next draw, after replacing the text.
  is_cursor_reset: bool,
}

impl DeveloperConsole {
  /// History length Up can walk back through.
  pub const HISTORY: usize = 100;

  /// Maximum suggestions shown at once, scrolled to the picked one, when height allows.
  pub const SHOWN_SUGGESTIONS: usize = 12;

  /// Gap between the suggestion popup and the field.
  const GAP: f32 = 4.0;

  /// Popup inner margin; border width and row gap follow.
  const MARGIN: f32 = 6.0;
  const STROKE: f32 = 1.0;
  const ROW_GAP: f32 = 2.0;

  /// Appends `entry` to the log.
  pub fn push(&mut self, entry: DeveloperEntry) {
    self.log.push(entry);
  }

  /// Returns the log and its filter.
  pub fn get_log(&self) -> &DeveloperLog {
    &self.log
  }

  /// Returns the keyboard to the input line on close, so it reopens there.
  pub(crate) fn close(&mut self) {
    self.log_view.stop_filtering();
  }

  /// Takes the lines entered since the last take, in order.
  pub fn take_entered(&mut self) -> Vec<String> {
    std::mem::take(&mut self.entered)
  }

  /// Takes the typed line if it changed since the last take.
  pub fn take_typed(&mut self) -> Option<String> {
    std::mem::take(&mut self.is_typed).then(|| self.input.clone())
  }

  /// Shows `suggestions` over the field with none picked; empty hides the popup.
  pub fn suggest(&mut self, suggestions: Vec<DeveloperSuggestion>) {
    self.suggestions = suggestions;
    self.picked = None;
  }

  /// Takes the line Tab requested to complete, if any.
  pub fn take_completing(&mut self) -> Option<String> {
    self.completing.take()
  }

  /// Replaces the typed line with the completed `line`, cursor at the end.
  pub fn complete(&mut self, line: String) {
    self.replace_input(line);
    self.browsed = None;
  }

  /// Returns the input field's id.
  fn get_line_id() -> egui::Id {
    egui::Id::unique("developer_console_line")
  }

  /// Returns whether a field outside the drawer, such as a panel's, has the keyboard. Only text fields take focus on
  /// click, and egui releases it when the field stops drawing, so the line reclaims it then.
  fn is_typing_elsewhere(ui: &egui::Ui) -> bool {
    ui.memory(|memory| {
      memory
        .focused()
        .is_some_and(|id| id != Self::get_line_id() && id != DeveloperLogView::get_filter_id())
    })
  }

  /// Draws the filter row, the bottom-anchored log, the input field submitted with Enter, and any suggestions above it,
  /// returning the popup's rect when shown.
  pub(crate) fn show(&mut self, ui: &mut egui::Ui) -> Option<egui::Rect> {
    let field_height: f32 = ui.spacing().interact_size.y + ui.spacing().item_spacing.y * 2.0;
    let is_typing_elsewhere: bool = Self::is_typing_elsewhere(ui);

    // The filter's keys go first, so neither field types them.
    self.log_view.take_keys(&mut self.log, ui);
    self.log_view.show_filter_row(&mut self.log, ui);
    DeveloperLogView::show_rows(&self.log, ui, ui.available_height() - field_height);

    // Taken before the field sees them: Tab would move the focus away, and the arrows are the popup's or the history's;
    // left alone while the filter's text field or a panel's has the keyboard.
    let is_line_typed: bool = !self.log_view.is_filtering() && !is_typing_elsewhere;
    let [is_tab, is_up, is_down]: [bool; 3] = [egui::Key::Tab, egui::Key::ArrowUp, egui::Key::ArrowDown]
      .map(|key| is_line_typed && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key)));

    if is_tab {
      match self.picked {
        Some(picked) => self.take_suggestion(picked),
        None => self.completing = Some(self.input.clone()),
      }
    }

    // Walking the history keeps the arrows, though a line recalled brings its own suggestions.
    if !self.suggestions.is_empty() && self.browsed.is_none() {
      if is_up {
        self.pick(-1);
      } else if is_down {
        self.pick(1);
      }
    } else if is_up {
      self.browse_back();
    } else if is_down {
      self.browse_forward();
    }

    let field = ui.add(
      egui::TextEdit::singleline(&mut self.input)
        .id(Self::get_line_id())
        .font(egui::TextStyle::Monospace)
        .desired_width(f32::INFINITY),
    );

    if field.changed() {
      self.browsed = None;
      self.is_typed = true;
    }

    if std::mem::take(&mut self.is_cursor_reset)
      && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), field.id)
    {
      let end = egui::text::CCursor::new(self.input.chars().count());

      state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
      state.store(ui.ctx(), field.id);
    }

    if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
      self.enter();
    }

    if field.clicked() {
      self.log_view.stop_filtering();
    }

    if !self.log_view.is_filtering() && !is_typing_elsewhere {
      field.request_focus();
    }

    let shown: Option<egui::InnerResponse<Option<usize>>> = self.show_suggestions(ui.ctx(), field.rect);

    if let Some(clicked) = shown.as_ref().and_then(|shown| shown.inner) {
      self.take_suggestion(clicked);
    }

    shown.map(|shown| shown.response.rect)
  }

  /// Shows a window of suggestions around the picked one in a popup above `field`, returning the clicked one and the
  /// popup's rect. Above the field it covers only the log, never the readouts and panels below the drawer.
  fn show_suggestions(&self, context: &egui::Context, field: egui::Rect) -> Option<egui::InnerResponse<Option<usize>>> {
    if self.suggestions.is_empty() {
      return None;
    }

    let shown_count: usize = Self::count_fitting(context, field);
    let start: usize = self.picked.map_or(0, |picked| (picked + 1).saturating_sub(shown_count));
    let end: usize = (start + shown_count).min(self.suggestions.len());
    let id: egui::Id = egui::Id::unique("developer_suggestions");
    // The height egui laid the popup out at last, none for one it has not sized yet.
    let before: Option<f32> = egui::AreaState::load(context, id)
      .and_then(|state| state.size)
      .map(|size| size.y);
    let mut clicked: Option<usize> = None;

    let shown: egui::InnerResponse<()> = egui::Area::new(id)
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::LEFT_BOTTOM)
      .fixed_pos(field.left_top() - egui::vec2(0.0, Self::GAP))
      .fade_in(false)
      .show(context, |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(235))
          .stroke(egui::Stroke::new(Self::STROKE, egui::Color32::from_gray(70)))
          .inner_margin(Self::MARGIN)
          .corner_radius(3.0)
          .show(ui, |ui| {
            egui::Grid::new("developer_suggestion_rows")
              .num_columns(2)
              .spacing(egui::vec2(16.0, Self::ROW_GAP))
              .show(ui, |ui| {
                for (index, suggestion) in self.suggestions.iter().enumerate().take(end).skip(start) {
                  let name = egui::RichText::new(&suggestion.text).monospace();

                  if ui.selectable_label(self.picked == Some(index), name).clicked() {
                    clicked = Some(index);
                  }

                  ui.label(
                    egui::RichText::new(&suggestion.hint)
                      .monospace()
                      .color(egui::Color32::from_gray(140)),
                  );
                  ui.end_row();
                }
              });

            let hidden: usize = self.suggestions.len() - (end - start);

            if hidden > 0 {
              ui.label(
                egui::RichText::new(format!("{hidden} more; Up and Down move through them"))
                  .monospace()
                  .color(egui::Color32::from_gray(110)),
              );
            }
          });
      });

    // egui lays an area out from the top its last height put it at and only then takes its new height, so a popup
    // standing by its bottom that changed height is painted off its place, over the field or short of it; one egui has
    // not sized yet paints nothing. Built again, it stands where its height now puts it.
    if before.is_none_or(|before| (before - shown.response.rect.height()).abs() > 0.5) {
      context.request_discard("the console's suggestions changed height");
    }

    Some(egui::InnerResponse::new(clicked, shown.response))
  }

  /// Returns how many suggestions fit above `field`: up to `SHOWN_SUGGESTIONS`, at least one, counting the "more" line
  /// as a row. This keeps egui from pushing a too-tall popup down past the drawer.
  fn count_fitting(context: &egui::Context, field: egui::Rect) -> usize {
    let row: f32 = context.global_style().spacing.interact_size.y + Self::ROW_GAP;
    let room: f32 = field.top() - Self::GAP - context.content_rect().top() - (Self::MARGIN + Self::STROKE) * 2.0;
    let rows: usize = (room / row).floor().max(0.0) as usize;

    rows.saturating_sub(1).clamp(1, Self::SHOWN_SUGGESTIONS)
  }

  /// Moves the pick by `step`, wrapping; from none, down picks the first and up the last.
  fn pick(&mut self, step: isize) {
    let count: usize = self.suggestions.len();

    self.picked = Some(match self.picked {
      None if step < 0 => count - 1,
      None => 0,
      Some(picked) => (picked + count).wrapping_add_signed(step) % count,
    });
  }

  /// Puts suggestion `index`'s line in the field, with a trailing space after a whole word and none after a group, so
  /// typing continues into it.
  fn take_suggestion(&mut self, index: usize) {
    let Some(suggestion) = self.suggestions.get(index) else {
      return;
    };

    self.complete(suggestion.line.clone());
  }

  /// Replaces the field text with `line`, cursor at the end, and marks it changed.
  fn replace_input(&mut self, line: String) {
    self.input = line;
    self.is_cursor_reset = true;
    self.is_typed = true;
  }

  /// Submits the typed line and adds it to history.
  fn enter(&mut self) {
    let entered: String = std::mem::take(&mut self.input);

    self.browsed = None;
    self.is_typed = true;

    if entered.trim().is_empty() {
      return;
    }

    if self.history.back() != Some(&entered) {
      if self.history.len() == Self::HISTORY {
        self.history.pop_front();
      }

      self.history.push_back(entered.clone());
    }

    self.entered.push(entered);
  }

  /// Shows the previous history line, or the last when none is shown.
  fn browse_back(&mut self) {
    let Some(last) = self.history.len().checked_sub(1) else {
      return;
    };
    let index: usize = self.browsed.map_or(last, |index| index.saturating_sub(1));

    self.show_history(Some(index));
  }

  /// Shows the next history line, or empty past the last.
  fn browse_forward(&mut self) {
    let Some(index) = self.browsed else {
      return;
    };

    self.show_history((index + 1 < self.history.len()).then_some(index + 1));
  }

  fn show_history(&mut self, index: Option<usize>) {
    let line: String = index
      .and_then(|index| self.history.get(index))
      .cloned()
      .unwrap_or_default();

    self.replace_input(line);
    self.browsed = index;
  }
}
