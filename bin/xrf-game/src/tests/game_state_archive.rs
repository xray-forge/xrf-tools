use std::thread::JoinHandle;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::EffectDefinitions;
use xrf_game_objects::{StateEncoder, StateKeys, StateReadMode, StateReader};
use xrf_game_world::GameWorld;

use crate::read::archive::game_state_check_part::GameStateCheckPart;
use crate::read::archive::game_state_check_read::GameStateCheckRead;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::tests::fixtures::{patrol_state, squad_state, state, walking_state};

/// Writes what `game` saves as one save.
fn encode(game: &GameState) -> Vec<u8> {
  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  game.write_saved(&mut encoder);
  encoder.finish().expect("a save")
}

/// Lists the fields of the struct `reader` stands at, those named in `nested` by their own fields.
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

/// A save names the state's parts as a load reads them back: the world's, the game's progress and the level's two.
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
      "world.stores.movers",
      "world.stores.stamina",
      "world.stores.inventory",
      "world.stores.weapons",
      "world.stores.bullets",
      "world.stores.health",
      "world.stores.attributes",
      "world.stores.effects",
      "world.stores.views",
      "world.stores.attacks",
      "world.stores.scripts",
      "world.stores.last_steps",
      "world.stores.navigation",
      "world.stores.alife",
      "world.stores.animation",
      "world.stores.bodies",
      "world.stores.corpses",
      "progress",
      "level.graph_level",
      "level.entered",
    ]
  );
}

/// Every part of a squad's, a patrol's and a walker's world reads back strictly writing the same save.
#[test]
fn reads_back_every_part_of_a_squad_a_patrol_and_a_walker_the_same() {
  for (name, game) in [
    ("empty", state()),
    ("squad", squad_state()),
    ("patrol", patrol_state()),
    ("walker", walking_state()),
  ] {
    let keys: StateKeys<'_> = game.static_data.get_state_keys();
    let parts: Vec<GameStateCheckPart> = GameStateCheckRead::check_parts(&game.world, &game.progress, &keys);

    assert!(parts.iter().all(|part| !part.is_failed()), "{name}: {parts:?}");
  }
}

/// A save holds the loop thread only for the world's copy: the copy and the key tables it names game data by move to
/// another thread, which writes them while the loop steps on. This builds only while both may cross threads.
#[test]
fn writes_a_copy_of_the_world_on_another_thread_the_loop_handed_it_to() {
  let game: GameState = squad_state();
  let snapshot: GameWorld<GameStores> = game.world.clone();
  let progress: GameProgress = game.progress.clone();
  let effects: EffectDefinitions = game.static_data.effects.clone();
  let attributes: AttributeRegistry = game.static_data.attributes.clone();
  let writing: JoinHandle<Vec<GameStateCheckPart>> = std::thread::spawn(move || {
    let keys: StateKeys<'_> = StateKeys::default().with(&effects).with(&attributes);

    GameStateCheckRead::check_parts(&snapshot, &progress, &keys)
  });
  let parts: Vec<GameStateCheckPart> = writing.join().expect("a writing thread");
  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let own: Vec<GameStateCheckPart> = GameStateCheckRead::check_parts(&game.world, &game.progress, &keys);

  assert!(parts.iter().all(|part| !part.is_failed()), "{parts:?}");
  assert_eq!(
    parts.iter().map(|part| part.bytes).collect::<Vec<usize>>(),
    own.iter().map(|part| part.bytes).collect::<Vec<usize>>(),
    "the copy writes the save the loop's state writes"
  );
}
