use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_game_expression::ExpressionRole;
use xrf_game_objects::ObjectId;

use crate::event::script_event::ScriptEvent;
use crate::event::script_event_kind::ScriptEventKind;
use crate::event::script_object_event::ScriptObjectEvent;

#[test]
fn names_each_kind_by_the_word_a_definition_writes() {
  let DefinitionValueType::Choice(words) = ScriptEventKind::describe() else {
    panic!("a kind is a choice");
  };

  assert_eq!(words.len(), ScriptEventKind::LIST.len());

  for word in words {
    assert_eq!(
      ScriptEventKind::parse(word.name).map(ScriptEventKind::get_name),
      Ok(word.name)
    );
  }
}

#[test]
fn an_event_gives_an_entity_for_each_role_of_its_kind() {
  let (object, other): (ObjectId, ObjectId) = (ObjectId::of_index(1), ObjectId::of_index(2));

  for event in [
    ScriptEvent::Hit {
      amount: 1.0,
      who: other,
      bone: None,
    },
    ScriptEvent::Death { killer: Some(other) },
    ScriptEvent::WeaponFired {
      weapon: other,
      rounds: 1,
    },
    ScriptEvent::WeaponJammed { weapon: other },
    ScriptEvent::ItemAdded { item: other },
    ScriptEvent::ItemRemoved { item: other },
    ScriptEvent::VolumeEntered { who: other },
    ScriptEvent::VolumeExited { who: other },
  ] {
    let kind: ScriptEventKind = event.get_kind();
    let given: Vec<ExpressionRole> = ScriptObjectEvent { object, event }
      .get_roles()
      .iter()
      .map(|(role, _)| role)
      .collect();

    assert_eq!(given, kind.get_roles(), "{kind:?}");
  }
}
