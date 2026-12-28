//! Tests the visual rows set by the spawn, the section and the specific character.

use std::sync::Arc;

use crate::id::object_id::ObjectId;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::registry::object_registry::ObjectRegistry;
use crate::tests::fixtures::{LEVEL, record};

fn visual(name: &str) -> ObjectVisual {
  ObjectVisual { name: Arc::from(name) }
}

#[test]
fn keeps_a_model_name_trimmed_and_without_its_extension() {
  assert_eq!(
    ObjectVisual::of_name(" monsters\\dog\\dog_red.OGF "),
    Some(visual("monsters\\dog\\dog_red"))
  );
  assert_eq!(
    ObjectVisual::of_name("actors\\stalker"),
    Some(visual("actors\\stalker"))
  );
  assert_eq!(ObjectVisual::of_name("  "), None);
  assert_eq!(ObjectVisual::of_name(".ogf"), None);
}

#[test]
fn takes_a_picked_character_visual_and_forgets_the_row_on_release() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = registry.create(record(), Some(*LEVEL)).expect("created");

  assert!(registry.set_visual(id, visual("actors\\stalker_section")));
  assert!(registry.set_trader(
    id,
    ObjectTrader {
      profile: String::from("stalker"),
      character: None,
      rank: None,
      reputation: None,
      is_infinite_ammo: false,
    }
  ));

  // A character without a visual keeps the one from the section.
  registry.assign_character(
    id,
    ObjectCharacter {
      id: String::from("plain"),
      rank: None,
      reputation: None,
      visual: None,
    },
  );
  assert_eq!(registry.get_visuals().get(id), Some(&visual("actors\\stalker_section")));

  registry.assign_character(
    id,
    ObjectCharacter {
      id: String::from("dressed"),
      rank: None,
      reputation: None,
      visual: Some(visual("actors\\stalker_dressed")),
    },
  );
  assert_eq!(registry.get_visuals().get(id), Some(&visual("actors\\stalker_dressed")));

  registry.release(id);
  assert!(registry.get_visuals().is_empty());
  assert!(!registry.set_visual(ObjectId::of_index(7), visual("actors\\stalker")));
}
