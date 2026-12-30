//! Tables of definitions: their order, their ids, and the names by which a save keeps those ids.

use xrf_collections::BTreeMap;
use xrf_definition::DefinitionLayer;
use xrf_game_serialization::{StateKey, StateKeySpace};

use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::table::definition_id::DefinitionId;
use crate::table::definition_table::DefinitionTable;
use crate::tests::fixtures::{BASE, Effect, MOD, RIFLE, layer};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SlotId(StateKey);

impl DefinitionId for SlotId {
  const SPACE: &'static str = "slots";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}

/// Creates a table of slots with their places as definitions, in the order of those.
fn table(slots: &[(&str, u32)]) -> DefinitionTable<SlotId, u32> {
  let slots: BTreeMap<String, u32> = slots
    .iter()
    .map(|(name, order)| (String::from(*name), *order))
    .collect();

  DefinitionTable::in_order(slots, |order| *order)
}

#[test]
fn keeps_definitions_in_their_order_and_by_name_where_they_share_a_place() {
  let slots: DefinitionTable<SlotId, u32> = table(&[("belt", 30), ("rifle", 10), ("knife", 20), ("bolt", 20)]);

  assert_eq!(
    slots.iter_names().collect::<Vec<&str>>(),
    ["rifle", "bolt", "knife", "belt"]
  );
  assert_eq!(
    slots.iter().map(|(_, order)| *order).collect::<Vec<u32>>(),
    [10, 20, 20, 30]
  );
}

#[test]
fn finds_a_definition_by_id_by_name_and_by_the_key_a_save_keeps() {
  let slots: DefinitionTable<SlotId, u32> = table(&[("belt", 30), ("rifle", 10)]);

  assert_eq!(slots.get_space(), "slots");
  assert_eq!(slots.get_count(), 2);

  for (index, name) in (0..).zip(["rifle", "belt"]) {
    let id: SlotId = slots.find(name).expect("declared");

    assert_eq!(id.0, StateKey::named(index, name));
    assert_eq!(slots.get_id(index), Some(id));
    assert_eq!(slots.get_name(id), Some(name));
    assert_eq!(slots.find_key(index), Some(name));
    assert_eq!(slots.find_index(name), Some(index));
  }

  assert_eq!(slots.find("rifel"), None);
  assert_eq!(slots.find_closest("rifel"), Some("rifle"));
  assert_eq!(
    slots.get(SlotId(StateKey::named(2, "knife"))),
    None,
    "an id of other definitions"
  );
}

#[test]
fn takes_the_fingerprints_of_what_files_say_and_none_for_what_the_game_declares() {
  let read = |layers: &[DefinitionLayer]| -> DefinitionTable<SlotId, Effect> {
    let mut loader: DefinitionLoader = DefinitionLoader::new(DefinitionKinds::default().with::<Effect>(), layers);
    let mut effects: DefinitionTable<SlotId, Effect> = loader.read::<Effect>().into_iter().collect();
    let built_in: Effect = effects.iter().next().expect("an effect").1.clone();

    effects.push(String::from("built_in"), built_in);
    effects.read_fingerprints::<Effect>(&loader);

    effects
  };
  let fingerprints = |table: &DefinitionTable<SlotId, Effect>| -> Vec<Option<u64>> {
    (0..table.get_count())
      .map(|index| table.find_fingerprint(index))
      .collect()
  };
  let base: DefinitionLayer = layer(&[(BASE, RIFLE)]);
  let before: Vec<Option<u64>> = fingerprints(&read(std::slice::from_ref(&base)));
  let after: Vec<Option<u64>> = fingerprints(&read(&[base, layer(&[(MOD, "![effect.burning]\nkind = timed\n")])]));

  assert!(before[0].is_some());
  assert_eq!(before[0], after[0], "bleeding stays as it was");
  assert_ne!(before[1], after[1], "burning was patched");
  assert_eq!((before[2], after[2]), (None, None));
}
