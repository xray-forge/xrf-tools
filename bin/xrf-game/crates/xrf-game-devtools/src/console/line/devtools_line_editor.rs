use xrf_collections::VecDeque;

use crate::console::line::devtools_line_key::DevtoolsLineKey;
use crate::console::line::devtools_line_origin::DevtoolsLineOrigin;
use crate::console::line::devtools_suggestion::DevtoolsSuggestion;

/// The console's line as it is edited: its text, the lines entered before it and the suggestions for it. Drawing
/// belongs to `DevtoolsLineView`, so what each key does is readable without a UI.
///
/// A suggestion or an entered line stands in the line in place of the text typed, which is kept as the draft until it
/// is put back or the line is gone on from. Only typed text is reported for the game to suggest from.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsLineEditor {
  text: String,
  origin: DevtoolsLineOrigin,
  /// The line as typed, while another stands in its place.
  draft: String,
  /// Entered lines, oldest first, without immediate repeats.
  history: VecDeque<String>,
  suggestions: Vec<DevtoolsSuggestion>,
  /// Entered lines the game has not taken yet.
  entered: Vec<String>,
  /// Line asked completed, not taken yet.
  completing: Option<String>,
  /// Whether text was typed since last reported.
  is_typed: bool,
  /// Whether the text was replaced since last drawn, which leaves the cursor to be moved to its end.
  is_replaced: bool,
}

impl DevtoolsLineEditor {
  /// History length Up can walk back through.
  const HISTORY: usize = 100;

  pub(crate) fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the suggestions showing; none while they are hidden.
  pub(crate) fn get_suggestions(&self) -> &[DevtoolsSuggestion] {
    &self.suggestions
  }

  /// Returns the index of the suggestion standing in the line, if one does.
  pub(crate) fn get_picked(&self) -> Option<usize> {
    match self.origin {
      DevtoolsLineOrigin::Suggestion(index) => Some(index),
      DevtoolsLineOrigin::Typed | DevtoolsLineOrigin::History(_) => None,
    }
  }

  /// Takes `text` as the line typed.
  pub(crate) fn type_text(&mut self, text: String) {
    self.text = text;
    self.follow();
  }

  /// Acts on `key`.
  pub(crate) fn press(&mut self, key: DevtoolsLineKey) {
    let is_suggesting: bool = !self.suggestions.is_empty();

    match key {
      DevtoolsLineKey::Submit => self.enter(),
      DevtoolsLineKey::Complete if self.get_picked().is_none() => self.completing = Some(self.text.clone()),
      DevtoolsLineKey::Complete => self.pick(1),
      DevtoolsLineKey::CompleteBack => self.pick(-1),
      DevtoolsLineKey::Up if is_suggesting => self.pick(-1),
      DevtoolsLineKey::Up => self.browse_back(),
      DevtoolsLineKey::Down if is_suggesting => self.pick(1),
      DevtoolsLineKey::Down => self.browse_forward(),
    }
  }

  /// Puts suggestion `index` in the line and goes on from it, as though it were typed.
  pub(crate) fn accept(&mut self, index: usize) {
    if let Some(suggestion) = self.suggestions.get(index) {
      let line: String = suggestion.line.clone();

      self.replace(line);
      self.follow();
    }
  }

  /// Shows `suggestions` with none picked; empty hides them.
  pub(crate) fn suggest(&mut self, suggestions: Vec<DevtoolsSuggestion>) {
    self.suggestions = suggestions;

    if self.get_picked().is_some() {
      self.origin = DevtoolsLineOrigin::Typed;
    }
  }

  /// Takes `line` as the completion asked for. One that adds nothing moves to the first suggestion instead, or asks
  /// for the suggestions again where they are hidden.
  pub(crate) fn complete(&mut self, line: String) {
    if line != self.text {
      self.replace(line);
      self.follow();
    } else if self.suggestions.is_empty() {
      self.follow();
    } else if !self.is_typed {
      // Suggestions for a line since typed over are left alone until the game answers it.
      self.pick(1);
    }
  }

  /// Hides the suggestions, putting back the line as typed where one of them stood in it. Returns whether any showed.
  pub(crate) fn dismiss(&mut self) -> bool {
    if self.suggestions.is_empty() {
      return false;
    }

    if self.get_picked().is_some() {
      self.restore();
    }

    self.suggestions.clear();
    self.is_typed = false;

    true
  }

  /// Returns whether a line entered waits to be taken.
  pub(crate) fn has_entered(&self) -> bool {
    !self.entered.is_empty()
  }

  /// Takes the lines entered since the last take, in order.
  pub(crate) fn take_entered(&mut self) -> Vec<String> {
    std::mem::take(&mut self.entered)
  }

  /// Takes the typed line if it changed since the last take.
  pub(crate) fn take_typed(&mut self) -> Option<String> {
    std::mem::take(&mut self.is_typed).then(|| self.text.clone())
  }

  /// Takes the line asked completed, if any.
  pub(crate) fn take_completing(&mut self) -> Option<String> {
    self.completing.take()
  }

  /// Takes whether the text was replaced since the last take, rather than typed.
  pub(crate) fn take_replaced(&mut self) -> bool {
    std::mem::take(&mut self.is_replaced)
  }

  /// Enters the line and keeps it in the history, leaving an empty one that nothing asked of the last is answered on.
  fn enter(&mut self) {
    let entered: String = std::mem::take(&mut self.text).trim().to_owned();

    self.suggestions.clear();
    self.completing = None;
    self.follow();

    if entered.is_empty() {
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

  /// Moves the pick by `step`, wrapping: from none, down picks the first and up the last. The suggestions stay as they
  /// are, so the next step goes on from it.
  fn pick(&mut self, step: isize) {
    let count: usize = self.suggestions.len();

    if count == 0 {
      return;
    }

    let index: usize = match self.get_picked() {
      Some(picked) => (picked + count).wrapping_add_signed(step) % count,
      None if step < 0 => count - 1,
      None => 0,
    };

    self.recall(
      DevtoolsLineOrigin::Suggestion(index),
      self.suggestions[index].line.clone(),
    );
  }

  /// Shows the entered line before the one shown, or the last when none is.
  fn browse_back(&mut self) {
    let index: Option<usize> = match self.origin {
      DevtoolsLineOrigin::History(index) => Some(index.saturating_sub(1)),
      DevtoolsLineOrigin::Typed | DevtoolsLineOrigin::Suggestion(_) => self.history.len().checked_sub(1),
    };

    if let Some(index) = index {
      self.recall(DevtoolsLineOrigin::History(index), self.history[index].clone());
    }
  }

  /// Shows the entered line after the one shown, or the line as typed past the last.
  fn browse_forward(&mut self) {
    let DevtoolsLineOrigin::History(index) = self.origin else {
      return;
    };

    match self.history.get(index + 1).cloned() {
      Some(line) => self.recall(DevtoolsLineOrigin::History(index + 1), line),
      None => self.restore(),
    }
  }

  /// Puts `line`, from `origin`, in place of the text typed, which is kept as the draft. It is not reported, so the
  /// keys go on through what it came from.
  fn recall(&mut self, origin: DevtoolsLineOrigin, line: String) {
    if self.origin == DevtoolsLineOrigin::Typed {
      self.draft = std::mem::take(&mut self.text);
    }

    self.origin = origin;
    self.is_typed = false;
    self.replace(line);
  }

  /// Puts the line back as it was typed.
  fn restore(&mut self) {
    let draft: String = std::mem::take(&mut self.draft);

    self.origin = DevtoolsLineOrigin::Typed;
    self.replace(draft);
  }

  /// Goes on from the text in the line as the typed one, reporting it.
  fn follow(&mut self) {
    self.origin = DevtoolsLineOrigin::Typed;
    self.draft.clear();
    self.is_typed = true;
  }

  /// Replaces the text by `line`.
  fn replace(&mut self, line: String) {
    self.text = line;
    self.is_replaced = true;
  }
}
