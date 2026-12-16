use std::sync::Arc;
use std::time::Instant;

use xrf_game_overlay::OverlayLoading;
use xrf_game_server::{GameLoadProgress, GameLoadStage};
use xrf_game_state::{GameSessionReadObserver, GameSessionReadStage};
use xrf_renderer_contract::{RenderLoadReport, RenderSettleReport};

use crate::load::game_loading::GameLoading;
use crate::load::game_loading_cut::GameLoadingCut;
use crate::load::game_loading_end::GameLoadingEnd;
use crate::tests::fixtures::{begin_load, create_idle_server};

#[test]
fn names_the_stages_running_and_the_streamings_counts() {
  let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(true)));
  let mut loading: GameLoading = GameLoading::new(
    begin_load(&mut create_idle_server()),
    String::from("all"),
    Arc::clone(&progress),
    Instant::now(),
  )
  .with_renderer();
  let load: RenderLoadReport = RenderLoadReport {
    sectors: 30,
    sectors_total: 100,
    textures: 470,
    textures_total: 900,
    ..RenderLoadReport::default()
  };

  GameSessionReadObserver::begin(&*progress, GameSessionReadStage::Physics);
  loading.advance_streaming(&load);

  let shown: OverlayLoading = loading.describe(Some(load));

  assert_eq!(shown.title, "Loading all");
  // The server's five stages and the view's renderer and streaming, each an equal share, streaming half done.
  assert!((shown.progress - 0.5 / 7.0).abs() < 1e-6);
  assert_eq!(
    shown.detail,
    "Building the level's collision · Starting the renderer · Streaming the level: sectors 30 of 100, textures 470 of \
     900"
  );
}

// A level shown anew ends on any cut its own scene settled; a save put in place only on the cut declared for it, so a
// cut of the place before, settled late or declared before the restore, never ends it.
#[test]
fn ends_a_load_only_on_its_own_cut_settled() {
  let restore: GameLoadingCut = GameLoadingCut::Restore { before: 4 };

  assert!(!GameLoadingCut::Scene.is_settled(0, 0), "a scene with nothing settled");
  assert!(GameLoadingCut::Scene.is_settled(1, 0));
  assert!(!restore.is_settled(9, 4), "settled, but the save not yet put in place");
  assert!(
    !restore.is_settled(6, 7),
    "put in place as cut 7, an earlier cut settled"
  );
  assert!(restore.is_settled(7, 7));
  assert!(restore.is_settled(8, 7), "a later cut over the place loaded");
}

// While the view draws, a load ends only on its cut drawn whole on a ready level; while it draws nothing, on the ready
// level alone once its cut is declared, a restore's once the save is put in place.
#[test]
fn ends_a_load_on_readiness_alone_while_its_view_is_hidden() {
  let settle = |settled: u64, is_hidden: bool| RenderSettleReport {
    scene: 1,
    settled,
    is_hidden,
  };
  let restore: GameLoadingCut = GameLoadingCut::Restore { before: 4 };

  assert_eq!(
    GameLoadingCut::Scene.find_end(true, settle(0, false), 0),
    None,
    "drawn, nothing settled"
  );
  assert_eq!(
    GameLoadingCut::Scene.find_end(true, settle(1, false), 0),
    Some(GameLoadingEnd::Settled)
  );
  assert_eq!(
    GameLoadingCut::Scene.find_end(false, settle(0, true), 0),
    None,
    "hidden, not ready"
  );
  assert_eq!(
    GameLoadingCut::Scene.find_end(true, settle(0, true), 0),
    Some(GameLoadingEnd::Unseen)
  );
  assert_eq!(
    restore.find_end(true, settle(0, true), 4),
    None,
    "hidden, the save not yet in place"
  );
  assert_eq!(restore.find_end(true, settle(0, true), 5), Some(GameLoadingEnd::Unseen));
  assert_eq!(
    restore.find_end(true, settle(5, true), 5),
    Some(GameLoadingEnd::Settled)
  );
}
