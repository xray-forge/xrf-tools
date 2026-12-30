use std::sync::Arc;
use std::thread::JoinHandle;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::WorldGraph;
use xrf_game_serialization::StateKeys;
use xrf_game_state::fixtures::fixture_states::{patrol_state, squad_state, state, walking_state};
use xrf_game_state::{GameSaved, GameState};

use crate::read::state_check::game_state_check_part::GameStateCheckPart;
use crate::read::state_check::game_state_check_read::GameStateCheckRead;

#[test]
fn reads_back_every_part_of_a_squad_a_patrol_and_a_walker_the_same() {
  for (name, game) in [
    ("empty", state()),
    ("squad", squad_state()),
    ("patrol", patrol_state()),
    ("walker", walking_state()),
  ] {
    let keys: StateKeys<'_> = game.static_data.get_state_keys();
    let parts: Vec<GameStateCheckPart> = GameStateCheckRead::check_parts(&game.take_saved(), &keys);

    assert!(parts.iter().all(|part| !part.is_failed()), "{name}: {parts:?}");
    assert!(
      ["progress", "rules", "level"]
        .iter()
        .all(|name| parts.iter().any(|part| part.name == *name)),
      "{name}: {parts:?}"
    );
  }
}

/// This compiles only while the snapshot and its key tables can cross threads.
#[test]
fn writes_a_snapshot_on_another_thread_the_loop_handed_it_to() {
  let game: GameState = squad_state();
  let snapshot: GameSaved = game.take_saved();
  let effects: EffectDefinitions = game.static_data.effects.clone();
  let attributes: AttributeRegistry = game.static_data.attributes.clone();
  let graph: Arc<WorldGraph> = Arc::clone(&game.static_data.graph);
  let writing: JoinHandle<Vec<GameStateCheckPart>> = std::thread::spawn(move || {
    let keys: StateKeys<'_> = StateKeys::default()
      .with(effects.get_key_space())
      .with(&attributes)
      .with(&*graph);

    GameStateCheckRead::check_parts(&snapshot, &keys)
  });
  let parts: Vec<GameStateCheckPart> = writing.join().expect("a writing thread");
  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let own: Vec<GameStateCheckPart> = GameStateCheckRead::check_parts(&game.take_saved(), &keys);

  assert!(parts.iter().all(|part| !part.is_failed()), "{parts:?}");
  assert_eq!(
    parts.iter().map(|part| part.bytes).collect::<Vec<usize>>(),
    own.iter().map(|part| part.bytes).collect::<Vec<usize>>(),
    "the copy writes the save the loop's state writes"
  );
}
