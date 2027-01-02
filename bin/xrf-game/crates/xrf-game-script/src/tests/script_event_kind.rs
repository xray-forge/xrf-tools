use std::sync::Arc;

use xrf_game_definition::{DefinitionChoice, DefinitionValue, DefinitionValueType};
use xrf_game_expression::{ExpressionFieldValue, ExpressionType};
use xrf_game_objects::ObjectId;

use crate::event::script_event::ScriptEvent;
use crate::event::script_event_kind::ScriptEventKind;

#[test]
fn names_each_kind_by_the_word_a_definition_writes() {
  let DefinitionValueType::Choice(words) = ScriptEventKind::describe() else {
    panic!("a kind is a choice");
  };

  assert_eq!(words.len(), ScriptEventKind::LIST.len());

  for word in words {
    assert_eq!(
      ScriptEventKind::parse(word.name).map(|kind| kind.get_name()),
      Ok(word.name)
    );
  }
}

/// Values are paired with the fields by their order alone.
#[test]
fn an_event_gives_each_field_of_its_kind_a_value_of_its_type() {
  let (subject, other): (ObjectId, ObjectId) = (ObjectId::of_index(1), ObjectId::of_index(2));
  let bone: Option<String> = Some(String::from("head"));

  for event in [
    ScriptEvent::Hit {
      subject,
      attacker: other,
      amount: 1.0,
      bone: bone.clone(),
    },
    ScriptEvent::Death {
      subject,
      killer: Some(other),
    },
    ScriptEvent::WeaponFired {
      subject,
      weapon: other,
      rounds: 1,
    },
    ScriptEvent::WeaponJammed { subject, weapon: other },
    ScriptEvent::ItemAdded { subject, item: other },
    ScriptEvent::ItemRemoved { subject, item: other },
    ScriptEvent::VolumeEntered { subject, volume: other },
    ScriptEvent::VolumeExited { subject, volume: other },
    ScriptEvent::Jumped { subject },
    ScriptEvent::Landed { subject, speed: 1.0 },
    ScriptEvent::HitRefused {
      subject,
      attacker: other,
      amount: 1.0,
      bone,
      handler: Arc::from("god_mode"),
    },
  ] {
    let kind: ScriptEventKind = event.get_kind().expect("one of the game's own");
    let fields: Vec<ExpressionType> = kind.list_fields().iter().map(|field| field.field.r#type).collect();
    let values: Vec<Option<ExpressionFieldValue>> = event.list_values();

    assert_eq!(
      values
        .iter()
        .map(|value| value.as_ref().expect("a value").get_type())
        .collect::<Vec<ExpressionType>>(),
      fields,
      "{kind:?}"
    );
    assert_eq!(values[0], Some(ExpressionFieldValue::Object(subject)), "{kind:?}");
  }
}
