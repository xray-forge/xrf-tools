use std::collections::VecDeque;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_log::DeveloperLog;
use crate::console::developer_log_view::DeveloperLogView;
use crate::console::developer_suggestion::DeveloperSuggestion;

/// The console's drawer: its log of entries (`DeveloperLog`: records, lines entered and their answers, filtered) drawn
/// by its view (`DeveloperLogView`), what is typed into it, and the lines entered, which the game takes to run
/// (`take_entered`) and answers by pushing entries back.
///
/// As a line is typed the game is told (`take_typed`) and answers with suggestions (`suggest`), listed in a popup over
/// the field, each with a hint. Up and Down move through them while they show, and through the lines entered before
/// while they do not or a line recalled shows; Tab takes the one picked, or asks the game to complete the line as far
/// as it can (`take_completing`, answered by `complete`).
#[derive(Debug, Default)]
pub struct DeveloperConsole {
  log: DeveloperLog,
  /// How the log is drawn, and whether its filter's field has the keyboard.
  log_view: DeveloperLogView,
  input: String,
  entered: Vec<String>,
  /// The lines entered, oldest first, without one repeated straight after itself.
  history: VecDeque<String>,
  /// Which of them the field shows, none while it shows what is being typed.
  browsed: Option<usize>,
  /// What the line being typed may become, as the game last suggested.
  suggestions: Vec<DeveloperSuggestion>,
  /// Which suggestion is picked, none until Up or Down picks one.
  picked: Option<usize>,
  /// Whether the line changed since the game was last told.
  is_typed: bool,
  /// The line Tab asked to complete, not yet taken.
  completing: Option<String>,
  /// Whether the field's cursor goes to its end at the next draw, after its text was replaced.
  is_cursor_reset: bool,
}

impl DeveloperConsole {
  /// How many entered lines Up walks back through.
  pub const HISTORY: usize = 100;

  /// How many suggestions the popup shows at once, scrolled to the one picked, where the window leaves the height.
  pub const SHOWN_SUGGESTIONS: usize = 12;

  /// How far the suggestions' popup stands over the field.
  const GAP: f32 = 4.0;

  /// The popup's margin inside its border, its border's width, and the gap between its rows.
  const MARGIN: f32 = 6.0;
  const STROKE: f32 = 1.0;
  const ROW_GAP: f32 = 2.0;

  /// Adds `entry` at the bottom of its log.
  pub fn push(&mut self, entry: DeveloperEntry) {
    self.log.push(entry);
  }

  /// Its log: what it holds and the filter that shows it.
  pub fn get_log(&self) -> &DeveloperLog {
    &self.log
  }

  /// Leaves the keyboard with the line being typed, as the drawer closes, so it opens again on the line.
  pub(crate) fn close(&mut self) {
    self.log_view.stop_filtering();
  }

  /// The lines entered since the last take, in order, for the game to run.
  pub fn take_entered(&mut self) -> Vec<String> {
    std::mem::take(&mut self.entered)
  }

  /// The line being typed, where it changed since the last take, for the game to suggest from.
  pub fn take_typed(&mut self) -> Option<String> {
    std::mem::take(&mut self.is_typed).then(|| self.input.clone())
  }

  /// Lists `suggestions` over the field, none picked; none hides the popup.
  pub fn suggest(&mut self, suggestions: Vec<DeveloperSuggestion>) {
    self.suggestions = suggestions;
    self.picked = None;
  }

  /// The line Tab asked to complete since the last take, none where it was not pressed.
  pub fn take_completing(&mut self) -> Option<String> {
    self.completing.take()
  }

  /// Replaces the line being typed with `line`, as completed, the cursor at its end.
  pub fn complete(&mut self, line: String) {
    self.replace_input(line);
    self.browsed = None;
  }

  /// The id of the field typed into, so the keyboard is known to be its own.
  fn get_line_id() -> egui::Id {
    egui::Id::unique("developer_console_line")
  }

  /// Whether a field outside the drawer, a panel's, has the keyboard, as egui holds it: only a text field takes the
  /// keyboard on a click, and egui lets it go once the field is no longer drawn, so the line takes it back then.
  fn is_typing_elsewhere(ui: &egui::Ui) -> bool {
    ui.memory(|memory| {
      memory
        .focused()
        .is_some_and(|id| id != Self::get_line_id() && id != DeveloperLogView::get_filter_id())
    })
  }

  /// Draws it into `ui`: the filter's row, its log's rows in a scroll held to the bottom, then the field typed into,
  /// which a press of Enter submits, and over it the suggestions, answering where their popup stands while it shows.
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

  /// Lists the suggestions in a popup standing on `field`, a window of them around the one picked, answering the one
  /// clicked and where the popup stands. Over the field, so it lies on the drawer's log and never reaches below the
  /// drawer, where the frame readout and the panels stand.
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

  /// How many suggestions the popup lists at once: `SHOWN_SUGGESTIONS`, fewer where the window leaves less height over
  /// `field`, one at least. Held so, egui never pushes a popup taller than that room down over the field and past the
  /// drawer to keep it on the screen; the line saying how many more there are is counted as a row.
  fn count_fitting(context: &egui::Context, field: egui::Rect) -> usize {
    let row: f32 = context.global_style().spacing.interact_size.y + Self::ROW_GAP;
    let room: f32 = field.top() - Self::GAP - context.content_rect().top() - (Self::MARGIN + Self::STROKE) * 2.0;
    let rows: usize = (room / row).floor().max(0.0) as usize;

    rows.saturating_sub(1).clamp(1, Self::SHOWN_SUGGESTIONS)
  }

  /// Picks the suggestion `step` from the one picked, wrapping round; the first going down from none, the last going
  /// up.
  fn pick(&mut self, step: isize) {
    let count: usize = self.suggestions.len();

    self.picked = Some(match self.picked {
      None if step < 0 => count - 1,
      None => 0,
      Some(picked) => (picked + count).wrapping_add_signed(step) % count,
    });
  }

  /// Puts the line the suggestion at `index` makes in the field: what was typed before its word, then the word, with a
  /// space after a whole word so what follows is typed next, none after a group, so the next Tab or keystroke goes on
  /// into it.
  fn take_suggestion(&mut self, index: usize) {
    let Some(suggestion) = self.suggestions.get(index) else {
      return;
    };

    self.complete(suggestion.line.clone());
  }

  /// Replaces the field's text with `line`, the cursor at its end, and tells the game it changed.
  fn replace_input(&mut self, line: String) {
    self.input = line;
    self.is_cursor_reset = true;
    self.is_typed = true;
  }

  /// Hands the typed line to the game and keeps it in the history.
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

  /// Fills the field with the line entered before the one it shows, the last for none.
  fn browse_back(&mut self) {
    let Some(last) = self.history.len().checked_sub(1) else {
      return;
    };
    let index: usize = self.browsed.map_or(last, |index| index.saturating_sub(1));

    self.show_history(Some(index));
  }

  /// Fills the field with the line entered after the one it shows, empty past the last.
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
