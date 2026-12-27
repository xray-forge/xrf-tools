use xrf_game_definition::{DefinitionValue, DefinitionValueType};

use crate::event::script_event_kind::ScriptEventKind;

#[test]
fn names_each_kind_by_the_word_a_definition_writes() {
  let DefinitionValueType::Choice(words) = ScriptEventKind::describe() else {
    panic!("a kind is a choice");
  };

  for word in words {
    assert_eq!(
      ScriptEventKind::parse(word.name).map(ScriptEventKind::get_name),
      Ok(word.name)
    );
  }
}
