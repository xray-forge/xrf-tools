use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReader};

use crate::fixtures::fixture_states::state;
use crate::state::game_state::GameState;

fn encode(game: &GameState) -> Vec<u8> {
  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  game.write_saved(&mut encoder);
  encoder.finish().expect("a save")
}

/// Fields named in `nested` are listed by their own fields.
fn read_names(reader: &mut StateReader<'_>, prefix: &str, nested: &[&str]) -> Vec<String> {
  let mut names: Vec<String> = Vec::new();

  reader.begin_struct().expect("a struct");

  while let Some(field) = reader.read_field().expect("a field") {
    let name: String = format!("{prefix}{field}");

    if nested.contains(&name.as_str()) {
      names.extend(read_names(reader, &format!("{name}."), nested));
    } else {
      reader.skip_field("GameState", field).expect("a field's value");
      names.push(name);
    }
  }

  reader.end_struct().expect("the struct's end");

  names
}

#[test]
fn names_every_part_of_the_state_a_save_keeps() {
  let game: GameState = state();
  let bytes: Vec<u8> = encode(&game);
  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let mut reader: StateReader<'_> = StateReader::new(&bytes, StateReadMode::Tolerant, &keys).expect("a name table");

  assert_eq!(
    read_names(&mut reader, "", &["world", "world.stores", "level"]),
    [
      "world.objects",
      "world.player",
      "world.random",
      "world.stores.intents",
      "world.stores.requests",
      "world.stores.movers",
      "world.stores.character_bodies",
      "world.stores.knockdowns",
      "world.stores.stamina",
      "world.stores.inventory",
      "world.stores.weapons",
      "world.stores.bullets",
      "world.stores.projectiles",
      "world.stores.rigid_bodies",
      "world.stores.explosions",
      "world.stores.health",
      "world.stores.attributes",
      "world.stores.effects",
      "world.stores.effect_requests",
      "world.stores.views",
      "world.stores.attacks",
      "world.stores.staggers",
      "world.stores.memories",
      "world.stores.scripts",
      "world.stores.last_steps",
      "world.stores.navigation",
      "world.stores.alife",
      "world.stores.animation",
      "world.stores.bodies",
      "world.stores.volumes",
      "world.stores.corpses",
      "world.stores.factions",
      "progress",
      "rules",
      "level.graph_level",
      "level.entered",
    ]
  );
}
