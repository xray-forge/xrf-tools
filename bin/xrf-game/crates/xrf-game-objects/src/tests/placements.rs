use xrf_error::XrfResult;

use crate::id::object_id::ObjectId;
use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::placements::Placements;
use crate::placement::story_id::StoryId;
use crate::record::object_item::ObjectItem;
use crate::record::object_rows::ObjectRows;
use crate::registry::object_registry::ObjectRegistry;
use crate::tests::fixtures::{LEVEL, placement};

fn key(level: Option<&str>, name: &str) -> String {
  PlacementKey::new(level, name).expect("a name").to_string()
}

fn refuse(placements: &mut Placements, placement: Placement) -> String {
  let added: XrfResult = placements.add(placement);

  added.expect_err("refused").to_string()
}

#[test]
fn spells_a_key_as_a_definitions_name() {
  assert_eq!(key(Some("zaton"), "zat_b12-key_1"), "zaton.zat_b12-key_1");
  assert_eq!(key(Some("Zaton"), "Meshes\\brkbl#0.ogf"), "zaton.meshes_brkbl_0_ogf");
  assert_eq!(key(None, "\u{444}ire 1"), "_ire_1");
  assert!(PlacementKey::new(Some("zaton"), "").is_err());
}

#[test]
fn refuses_two_placements_of_one_key_or_story_id_and_names_both() {
  let mut placements: Placements = Placements::default();
  let told = |name: &str| Placement {
    story_id: Some(StoryId::new("noah")),
    ..placement(name)
  };

  placements.add(told("clmbl#1")).expect("the first");

  assert!(
    refuse(&mut placements, placement("clmbl.1")).contains("'clmbl#1' and 'clmbl.1' share the key 'zaton.clmbl_1'")
  );
  assert!(refuse(&mut placements, told("other")).contains("'clmbl#1' and 'other' share the story id 'noah'"));
  assert_eq!(placements.len(), 1);
}

#[test]
fn makes_a_new_games_objects_in_the_order_placed_each_with_its_names_holder_and_rows() {
  let mut placements: Placements = Placements::default();
  let held: Placement = Placement {
    holder: Some(PlacementKey::new(Some("zaton"), "box").expect("a name")),
    story_id: Some(StoryId::new("medal")),
    rows: ObjectRows {
      item: Some(ObjectItem { condition: 0.5 }),
      ..ObjectRows::default()
    },
    ..placement("medal")
  };

  placements.add(held).expect("the medal");
  placements.add(placement("box")).expect("the box");

  let registry: ObjectRegistry = ObjectRegistry::of_placements(&placements);
  let [medal, container]: [ObjectId; 2] = [0, 1].map(ObjectId::of_index);

  assert_eq!(registry.find_by_placement("zaton.medal"), Some(medal));
  assert_eq!(registry.find_by_story_id("medal"), Some(medal));
  assert_eq!(registry.get_parent(medal), Some(container));
  assert_eq!(registry.count_on_level(*LEVEL), 2);
  assert_eq!(registry.get_items().get(medal), Some(&ObjectItem { condition: 0.5 }));
  assert_eq!(registry.get_items().get(container), None);
}
