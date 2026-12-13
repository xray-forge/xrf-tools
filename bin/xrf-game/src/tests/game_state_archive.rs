use std::thread::JoinHandle;

use xrf_game_effects::EffectDefinitions;
use xrf_game_objects::StateKeys;
use xrf_game_world::GameWorld;

use crate::read::archive::game_body_resources::GameBodyResources;
use crate::read::archive::game_state_check_part::GameStateCheckPart;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::tests::fixtures::squad_state;

/// A save holds the loop thread only for the world's copy: the copy and the key tables it names game data by move to
/// another thread, which writes them while the loop steps on. This builds only while both may cross threads.
#[test]
fn writes_a_copy_of_the_world_on_another_thread_the_loop_handed_it_to() {
  let game: GameState = squad_state();
  let snapshot: GameWorld<GameStores> = game.world.clone();
  let effects: EffectDefinitions = game.static_data.effects.clone();
  let writing: JoinHandle<Vec<GameStateCheckPart>> = std::thread::spawn(move || {
    let keys: StateKeys<'_> = StateKeys::default().with(&effects);
    let mut resources: GameBodyResources = GameBodyResources::of(&snapshot.stores.bodies);

    vec![
      GameStateCheckPart::check("objects", &snapshot.objects, &keys, None),
      GameStateCheckPart::check("movers", &snapshot.stores.movers, &keys, None),
      GameStateCheckPart::check("weapons", &snapshot.stores.weapons, &keys, None),
      GameStateCheckPart::check("effects", &snapshot.stores.effects, &keys, None),
      GameStateCheckPart::check("bodies", &snapshot.stores.bodies, &keys, Some(&mut resources)),
    ]
  });
  let parts: Vec<GameStateCheckPart> = writing.join().expect("a writing thread");
  let keys: StateKeys<'_> = StateKeys::default().with(&game.static_data.effects);
  let own: GameStateCheckPart = GameStateCheckPart::check("objects", &game.world.objects, &keys, None);

  assert!(parts.iter().all(|part| !part.is_failed()), "{parts:?}");
  assert_eq!(
    parts[0].bytes, own.bytes,
    "the copy writes the save the loop's state writes"
  );
}
