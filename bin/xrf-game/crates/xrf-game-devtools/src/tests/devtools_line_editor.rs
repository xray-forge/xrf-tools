use crate::console::line::devtools_line_editor::DevtoolsLineEditor;
use crate::console::line::devtools_line_key::DevtoolsLineKey;
use crate::console::line::devtools_suggestion::DevtoolsSuggestion;

/// Enters `line`.
fn enter(editor: &mut DevtoolsLineEditor, line: &str) {
  editor.type_text(line.to_owned());
  editor.press(DevtoolsLineKey::Submit);
}

/// Types `line`, reported and answered with a suggestion of each of `lines`.
fn type_suggested(editor: &mut DevtoolsLineEditor, line: &str, lines: &[&str]) {
  editor.type_text(line.to_owned());

  assert_eq!(editor.take_typed().as_deref(), Some(line));

  editor.suggest(
    lines
      .iter()
      .map(|line| DevtoolsSuggestion {
        text: (*line).to_owned(),
        hint: String::new(),
        line: (*line).to_owned(),
      })
      .collect(),
  );
}

#[test]
fn keeps_the_last_hundred_lines_entered_one_repeated_at_once_kept_once() {
  let mut editor: DevtoolsLineEditor = DevtoolsLineEditor::default();

  for index in 0..=100 {
    enter(&mut editor, &format!("line {index}"));
  }

  enter(&mut editor, " line 100 ");
  enter(&mut editor, "  ");

  assert_eq!(editor.take_entered().len(), 102, "each runs, but an empty one");

  editor.press(DevtoolsLineKey::Up);
  editor.press(DevtoolsLineKey::Up);

  assert_eq!(editor.get_text(), "line 99");

  for _ in 0..200 {
    editor.press(DevtoolsLineKey::Up);
  }

  assert_eq!(editor.get_text(), "line 1", "the oldest of a hundred");
}

#[test]
fn reports_only_what_is_typed_or_gone_on_from() {
  let mut editor: DevtoolsLineEditor = DevtoolsLineEditor::default();

  type_suggested(&mut editor, "s", &["settings", "status"]);
  editor.press(DevtoolsLineKey::Down);

  assert_eq!(editor.get_text(), "settings");
  assert_eq!(editor.take_typed(), None, "the suggestions stay to go on through");

  editor.accept(1);

  assert_eq!(editor.take_typed().as_deref(), Some("status"));
  assert_eq!(editor.get_picked(), None);

  enter(&mut editor, "pause");
  editor.take_typed();
  editor.press(DevtoolsLineKey::Up);

  assert_eq!(editor.get_text(), "pause");
  assert_eq!(
    editor.take_typed(),
    None,
    "no suggestions take the arrows from the history"
  );
}

#[test]
fn goes_through_the_suggestions_from_the_line_as_typed_and_back_to_it() {
  let mut editor: DevtoolsLineEditor = DevtoolsLineEditor::default();

  type_suggested(&mut editor, "s", &["settings", "status"]);

  for (key, shown) in [
    (DevtoolsLineKey::Up, "status"),
    (DevtoolsLineKey::Down, "settings"),
    (DevtoolsLineKey::Complete, "status"),
    (DevtoolsLineKey::CompleteBack, "settings"),
  ] {
    editor.press(key);

    assert_eq!(editor.get_text(), shown, "{key:?}");
  }

  assert!(editor.dismiss());
  assert_eq!(editor.get_text(), "s");
  assert!(editor.get_suggestions().is_empty());
}

#[test]
fn asks_a_completion_of_the_line_and_forgets_one_the_line_was_entered_before() {
  let mut editor: DevtoolsLineEditor = DevtoolsLineEditor::default();

  editor.type_text(String::from("se"));
  editor.press(DevtoolsLineKey::Complete);

  assert_eq!(editor.take_completing().as_deref(), Some("se"));

  editor.press(DevtoolsLineKey::Complete);
  editor.press(DevtoolsLineKey::Submit);

  assert_eq!(editor.take_completing(), None);
  assert_eq!(editor.take_entered(), ["se"]);
}
