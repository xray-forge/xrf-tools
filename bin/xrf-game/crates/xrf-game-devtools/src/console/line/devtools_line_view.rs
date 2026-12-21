use crate::console::line::devtools_line_editor::DevtoolsLineEditor;
use crate::console::line::devtools_line_key::DevtoolsLineKey;

/// Draws a `DevtoolsLineEditor`'s line as the console's text field.
pub(crate) struct DevtoolsLineView;

impl DevtoolsLineView {
  /// Returns the field's id.
  pub(crate) fn get_id() -> egui::Id {
    egui::Id::unique("devtools_console_line")
  }

  /// Returns the height the field takes, the gaps around it included.
  pub(crate) fn get_height(ui: &egui::Ui) -> f32 {
    ui.spacing().interact_size.y + ui.spacing().item_spacing.y * 2.0
  }

  /// Draws `editor`'s line, taking what is typed into it, then acts on `keys`, pressed beside that text.
  pub(crate) fn show(ui: &mut egui::Ui, editor: &mut DevtoolsLineEditor, keys: Vec<DevtoolsLineKey>) -> egui::Response {
    if editor.take_replaced() {
      Self::move_cursor_to_end(ui, editor.get_text());
    }

    let mut text: String = editor.get_text().to_owned();
    let field: egui::Response = ui.add(
      egui::TextEdit::singleline(&mut text)
        .id(Self::get_id())
        .font(egui::TextStyle::Monospace)
        .desired_width(f32::INFINITY),
    );

    if field.changed() {
      editor.type_text(text);
    }

    for key in keys {
      editor.press(key);
    }

    // Left to the field, which moves the cursor by it; at the line's end, where it moves nothing, it accepts the pick.
    if let Some(picked) = editor.get_picked()
      && ui.input(|input| input.key_pressed(egui::Key::ArrowRight))
      && Self::is_cursor_at_end(ui, editor.get_text())
    {
      editor.accept(picked);
    }

    field
  }

  /// Moves the text cursor to the end of `line`, the field's text.
  fn move_cursor_to_end(ui: &egui::Ui, line: &str) {
    let mut state: egui::text_edit::TextEditState =
      egui::TextEdit::load_state(ui.ctx(), Self::get_id()).unwrap_or_default();

    state.cursor.set_char_range(Some(Self::get_end(line)));
    state.store(ui.ctx(), Self::get_id());
  }

  /// Returns whether the text cursor stands at the end of `line`, the field's text.
  fn is_cursor_at_end(ui: &egui::Ui, line: &str) -> bool {
    egui::TextEdit::load_state(ui.ctx(), Self::get_id())
      .and_then(|state| state.cursor.char_range())
      .is_some_and(|range| range.primary.index == Self::get_end(line).primary.index)
  }

  /// Returns the text cursor standing at the end of `line`.
  fn get_end(line: &str) -> egui::text::CCursorRange {
    egui::text::CCursorRange::one(egui::text::CCursor::new(line.chars().count()))
  }
}
