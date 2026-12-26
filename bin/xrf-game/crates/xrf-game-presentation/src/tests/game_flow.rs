//! Loads as the flow shows them: matched by id, with failures kept except for a restored save's.

use std::sync::Arc;
use std::time::Instant;

use xrf_game_server::{GameLoadId, GameLoadKind, GameLoadProgress, GameServer};

use crate::load::game_loading::GameLoading;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_flow::GameFlow;
use crate::tests::fixtures::{begin_load, create_idle_server};

const FAILURE: &str = "it did not read";

fn begin(flow: &mut GameFlow, server: &mut GameServer<GamePresentationLoad>, kind: GameLoadKind) -> GameLoadId {
  let load: GameLoadId = begin_load(server);
  let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&[]));

  flow.begin_loading(
    kind,
    GameLoading::new(load, String::from("all"), progress, Instant::now()),
    0,
  );

  load
}

#[test]
fn keeps_why_a_load_failed_unless_its_asker_is_answered_it() {
  for (kind, shown) in [
    (GameLoadKind::Opening, Some(FAILURE)),
    (GameLoadKind::Travel, Some(FAILURE)),
    (GameLoadKind::Restore, None),
  ] {
    let mut flow: GameFlow = GameFlow::default();
    let load: GameLoadId = begin(&mut flow, &mut create_idle_server(), kind);

    assert!(flow.is_shown(load));

    flow.fail_loading(load, kind, String::from(FAILURE));

    assert!(!flow.is_shown(load), "{kind:?}: a load that failed is shown no more");
    assert_eq!(flow.take_failure().as_deref(), shown, "{kind:?}");
  }
}

#[test]
fn keeps_the_view_of_a_load_when_another_fails() {
  let mut server: GameServer<GamePresentationLoad> = create_idle_server();
  let mut flow: GameFlow = GameFlow::default();
  let stale: GameLoadId = begin(&mut flow, &mut server, GameLoadKind::Restore);
  let load: GameLoadId = begin(&mut flow, &mut server, GameLoadKind::Opening);

  flow.fail_loading(stale, GameLoadKind::Restore, String::from(FAILURE));

  assert!(flow.is_shown(load), "a stale failure took the new game's view down");
  assert!(flow.take_failure().is_none());
}
