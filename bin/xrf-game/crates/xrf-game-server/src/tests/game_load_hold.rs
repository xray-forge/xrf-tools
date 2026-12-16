use crate::load::game_load_hold::GameLoadHold;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;

#[test]
fn settles_once_ended_then_released() {
  let load: GameLoadId = GameLoadId::new(3);
  let mut hold: GameLoadHold = GameLoadHold::new(load, GameLoadKind::Opening);

  assert!(!hold.end(), "a load whose view still shows it stays held");
  assert!(hold.release(load));
}

#[test]
fn settles_once_released_then_ended() {
  let load: GameLoadId = GameLoadId::new(3);
  let mut hold: GameLoadHold = GameLoadHold::new(load, GameLoadKind::Opening);

  // A view giving way after its wait releases before a slow load ends.
  assert!(!hold.release(load), "a load still opening stays held");
  assert!(hold.end());
}

#[test]
fn ignores_a_release_of_another_load() {
  let mut hold: GameLoadHold = GameLoadHold::new(GameLoadId::new(3), GameLoadKind::Opening);

  assert!(!hold.release(GameLoadId::new(2)));
  assert!(!hold.end(), "a stale release did not release this load");
}
