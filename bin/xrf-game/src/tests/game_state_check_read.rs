use std::thread::JoinHandle;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::EffectDefinitions;
use xrf_game_objects::StateKeys;
use xrf_game_world::GameWorld;

use crate::read::archive::game_state_check_part::GameStateCheckPart;
use crate::read::archive::game_state_check_read::GameStateCheckRead;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::tests::fixture_states::{patrol_state, squad_state, state, walking_state};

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
