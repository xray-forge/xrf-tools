use xrf_game_objects::ObjectId;
use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReader, StateSerialize};

use crate::definition::fact_definitions::FactDefinitions;
use crate::definition::fact_id::FactId;
use crate::tests::fixtures::{FACTS, declare};
use crate::value::fact_value::FactValue;
use crate::world::fact_values::FactValues;
use crate::world::world_facts::WorldFacts;

fn get(definitions: &FactDefinitions, facts: &WorldFacts, name: &str) -> FactValue {
  definitions
    .find(name)
    .and_then(|fact| FactValues::new(definitions, facts).get(fact))
    .cloned()
    .expect("a declared fact")
}

/// Writes `facts` as a save of a game with `definitions`.
fn save(definitions: &FactDefinitions, facts: &WorldFacts) -> Vec<u8> {
  let keys: StateKeys<'_> = StateKeys::default().with(definitions.get_key_space());
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  facts.write(&mut encoder);
  encoder.finish().expect("a save")
}

/// Loads `bytes` into a game with `definitions`, with the lines reconciling them gives.
fn load(definitions: &FactDefinitions, bytes: &[u8]) -> (WorldFacts, Vec<String>) {
  let keys: StateKeys<'_> = StateKeys::default().with(definitions.get_key_space());
  let mut reader: StateReader<'_> = StateReader::new(bytes, StateReadMode::Tolerant, &keys).expect("a name table");
  let mut facts: WorldFacts = WorldFacts::read(&mut reader).expect("facts");
  let dropped: Vec<String> = facts.reconcile(definitions);

  (facts, dropped)
}

#[test]
fn reads_the_default_of_a_fact_until_it_is_set_and_keeps_every_value_set() {
  let definitions: FactDefinitions = declare(FACTS);
  let mut facts: WorldFacts = WorldFacts::default();

  for (name, text, value) in [
    ("robbed", None, FactValue::Boolean(true)),
    ("open", Some("false"), FactValue::Boolean(false)),
    ("brought", Some("3"), FactValue::Integer(3)),
    (
      "wanted",
      Some("medkit"),
      FactValue::Definition(Some(String::from("medkit"))),
    ),
    ("guide", Some("none"), FactValue::Entity(None)),
  ] {
    facts.set(&definitions, name, text).expect("set");
    assert_eq!(get(&definitions, &facts, name), value);
  }

  for (name, text) in [
    ("robbed", "false"),
    ("open", "true"),
    ("brought", "-2"),
    ("wanted", "bread"),
    ("guide", "none"),
  ] {
    let fact: FactId = definitions.find(name).expect("a declared fact");

    facts.set(&definitions, name, Some(text)).expect("set");
    assert_eq!(
      facts.get_stored(fact),
      definitions.get(fact).map(|declared| &declared.default),
      "{name}: set back to its default, it stays set"
    );
  }
}

#[test]
fn refuses_a_fact_nothing_declares_and_a_value_it_does_not_take() {
  let definitions: FactDefinitions = declare(FACTS);
  let mut facts: WorldFacts = WorldFacts::default();

  for (name, text, refusal) in [
    (
      "robed",
      None,
      "no definition declares a fact 'robed'; did you mean 'robbed'?",
    ),
    ("robbed", Some("1"), "fact 'robbed': '1' is neither 'true' nor 'false'"),
    ("brought", None, "fact 'brought': only a boolean is set without a value"),
    ("wanted", Some("vodka"), "fact 'wanted': nothing declares [item.vodka]"),
    (
      "guide",
      Some("7"),
      "fact 'guide': '7' is not 'none', the only text a fact that holds an object takes, as an id belongs to one game",
    ),
  ] {
    assert_eq!(
      facts.set(&definitions, name, text).map_err(|error| error.to_string()),
      Err(String::from(refusal))
    );
  }

  assert_eq!(facts, WorldFacts::default());
}

#[test]
fn loads_the_values_it_saved_and_drops_those_new_definitions_do_not_take() {
  let definitions: FactDefinitions = declare(FACTS);
  let mut facts: WorldFacts = WorldFacts::default();

  for (name, text) in [
    ("robbed", "true"),
    ("open", "false"),
    ("brought", "3"),
    ("wanted", "medkit"),
  ] {
    facts.set(&definitions, name, Some(text)).expect("set");
  }

  let bytes: Vec<u8> = save(&definitions, &facts);

  assert_eq!(load(&definitions, &bytes), (facts, Vec::new()));

  // `open` is gone, `brought` is of another type and `wanted` names an item that is gone.
  let changed: FactDefinitions = declare(
    "[item.bread]\n[fact.added]\n[fact.brought]\n[fact.robbed]\ndefault = true\n[fact.wanted]\ntype = \
     definition\nkind = item\n",
  );
  let (mut loaded, dropped) = load(&changed, &bytes);
  let mut kept: WorldFacts = WorldFacts::default();

  kept.set(&changed, "robbed", None).expect("set");
  assert_eq!(
    loaded.take_changed(),
    ["brought", "robbed", "wanted"].map(|name| changed.find(name).expect("a fact")),
    "each value dropped is a change, beside those the save had not told of"
  );
  kept.take_changed();
  assert_eq!(loaded, kept);
  assert_eq!(
    dropped,
    [
      "Fact 'brought' starts at its default: '3' is of another type",
      "Fact 'wanted' starts at its default: nothing declares [item.medkit]",
    ]
  );
}

#[test]
fn moves_only_the_facts_a_save_never_set_to_a_new_default() {
  let definitions: FactDefinitions = declare("[fact.settled]\n[fact.untouched]\n");
  let mut facts: WorldFacts = WorldFacts::default();

  facts.set(&definitions, "settled", None).expect("set");
  facts.set(&definitions, "settled", Some("false")).expect("set");

  let changed: FactDefinitions = declare("[fact.settled]\ndefault = true\n[fact.untouched]\ndefault = true\n");
  let (loaded, dropped) = load(&changed, &save(&definitions, &facts));

  assert!(dropped.is_empty(), "{dropped:?}");
  assert_eq!(get(&changed, &loaded, "settled"), FactValue::Boolean(false));
  assert_eq!(get(&changed, &loaded, "untouched"), FactValue::Boolean(true));
}

#[test]
fn adds_to_an_integer_within_its_range_and_sets_an_entity() {
  let definitions: FactDefinitions = declare(FACTS);
  let mut facts: WorldFacts = WorldFacts::default();

  facts.add(&definitions, "brought", 5).expect("added");
  facts.take_changed();
  facts.add(&definitions, "brought", 0).expect("added");
  assert!(facts.take_changed().is_empty(), "the value is the same");

  facts.add(&definitions, "brought", i32::MAX).expect("added");
  assert_eq!(get(&definitions, &facts, "brought"), FactValue::Integer(i32::MAX));

  facts
    .set_entity(&definitions, "guide", ObjectId::of_index(4))
    .expect("set");
  assert_eq!(
    get(&definitions, &facts, "guide"),
    FactValue::Entity(Some(ObjectId::of_index(4)))
  );

  assert_eq!(
    facts.add(&definitions, "robbed", 1).expect_err("refused").to_string(),
    "fact 'robbed': is no integer, so nothing is added to it"
  );
  assert!(
    facts
      .set_entity(&definitions, "brought", ObjectId::of_index(4))
      .is_err()
  );
}
