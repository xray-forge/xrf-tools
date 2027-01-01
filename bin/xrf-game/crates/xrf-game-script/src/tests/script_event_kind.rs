use std::sync::Arc;

use xrf_game_definition::{DefinitionChoice, DefinitionValue, DefinitionValueType};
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
      ScriptEventKind::parse(word.name).map(|kind| kind.get_name()),
      Ok(word.name)
    );
  }
}

/// A save keeps which events an object has callbacks for by this order.
#[test]
fn keeps_the_order_of_the_kinds() {
  assert_eq!(
    ScriptEventKind::LIST.map(|kind| kind.get_name()),
    [
      "hit",
      "death",
      "weapon_fired",
      "weapon_jammed",
      "item_added",
      "item_removed",
      "volume_entered",
      "volume_exited",
      "jumped",
      "landed",
      "hit_refused"
    ]
  );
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
    ScriptEvent::Jumped,
    ScriptEvent::Landed { speed: 1.0 },
    ScriptEvent::HitRefused {
      amount: 1.0,
      who: other,
      bone: None,
      handler: Arc::from("god_mode"),
    },
  ] {
    let kind: ScriptEventKind = event.get_kind();
    let given: usize = ScriptObjectEvent { object, event }
      .get_entities()
      .into_iter()
      .flatten()
      .count();

    assert_eq!(given, kind.get_role_names().len(), "{kind:?}");
  }
}
