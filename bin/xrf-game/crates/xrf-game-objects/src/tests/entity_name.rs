use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReader, StateSerialize};

use crate::record::entity_name::EntityName;

#[test]
fn spells_a_definitions_name_with_its_dots_and_a_sections_without() {
  for (text, name) in [
    ("wpn_ak74", "wpn_ak74"),
    (" WPN_AK74 ", "wpn_ak74"),
    ("My_Mod.Vest", "my_mod.vest"),
    ("clmbl#12", "clmbl_12"),
    ("a-b", "a-b"),
    ("", ""),
  ] {
    assert_eq!(EntityName::new(text).as_str(), name, "{text}");
  }

  assert_eq!(
    EntityName::of_section(" Ammo_5.45x39_fmj"),
    EntityName::new("ammo_5_45x39_fmj")
  );
}

#[test]
fn respells_the_text_of_json_and_saves_its_own_as_it_is() {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);
  let name: EntityName = serde_json::from_str("\"Ammo_9x18.fmj\"").expect("a name");

  assert_eq!(serde_json::to_string(&name).expect("JSON"), "\"ammo_9x18.fmj\"");

  name.write(&mut encoder);

  let saved: Vec<u8> = encoder.finish().expect("a save");
  let mut reader: StateReader<'_> = StateReader::new(&saved, StateReadMode::Strict, &keys).expect("a name table");

  assert_eq!(reader.read_whole::<EntityName>().expect("a name"), name);
}
