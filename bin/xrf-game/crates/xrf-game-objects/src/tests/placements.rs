use xrf_error::XrfResult;

use crate::id::object_id::ObjectId;
use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::placements::Placements;
use crate::placement::story_id::StoryId;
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
  assert_eq!(
    PlacementKey::new(Some("zaton"), "yard").expect("a name").get_name(),
    "yard"
  );
  assert_eq!(PlacementKey::new(None, "yard").expect("a name").get_name(), "yard");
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

  placements
    .add(placement("other"))
    .expect("a refused placement keeps no key");

  assert_eq!(placements.len(), 2);
}

#[test]
fn makes_a_new_games_objects_in_the_order_of_their_keys_each_with_its_names() {
  let mut placements: Placements = Placements::default();
  let named: Placement = Placement {
    story_id: Some(StoryId::new("medal")),
    ..placement("medal")
  };

  placements.add(placement("safe")).expect("the safe");
  placements.add(named).expect("the medal");

  let registry: ObjectRegistry = ObjectRegistry::of_placements(&placements);
  let medal: ObjectId = ObjectId::of_index(0);

  assert_eq!(registry.find_by_placement("zaton.medal"), Some(medal));
  assert_eq!(registry.find_by_story_id("medal"), Some(medal));
  assert_eq!(registry.count_on_level(*LEVEL), 2);
}
