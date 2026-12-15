use std::sync::Arc;

use xrf_game_overlay::OverlayLoading;
use xrf_renderer_contract::{RenderLoadReport, RenderSettleReport};

use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_loading::GameLoading;
use crate::load::game_loading_cut::GameLoadingCut;
use crate::load::game_loading_end::GameLoadingEnd;

#[test]
fn counts_each_stage_an_equal_share_and_a_running_one_its_fraction() {
  let progress: GameLoadProgress = GameLoadProgress::new(&[
    GameLoadStage::Tree,
    GameLoadStage::Level,
    GameLoadStage::Physics,
    GameLoadStage::Streaming,
  ]);

  assert!(progress.get_progress().abs() < 1e-6);

  progress.run(GameLoadStage::Tree, || ());
  progress.begin(GameLoadStage::Level);
  progress.advance(GameLoadStage::Streaming, 0.5);
  // A stage this load does not take changes nothing.
  progress.finish(GameLoadStage::Renderer);

  assert!((progress.get_progress() - 1.5 / 4.0).abs() < 1e-6);
  assert_eq!(
    progress.list_running(),
    vec![GameLoadStage::Level, GameLoadStage::Streaming]
  );
  assert!(!progress.is_done());

  for stage in [GameLoadStage::Level, GameLoadStage::Physics, GameLoadStage::Streaming] {
    progress.finish(stage);
  }

  assert!(progress.is_done());
  assert!((progress.get_progress() - 1.0).abs() < 1e-6);
}

#[test]
fn names_the_stages_running_and_the_streamings_counts() {
  let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(true, true)));
  let loading: GameLoading = GameLoading::new("all", Arc::clone(&progress));

  progress.begin(GameLoadStage::Physics);
  progress.advance(GameLoadStage::Streaming, 0.5);

  let shown: OverlayLoading = loading.describe(Some(RenderLoadReport {
    sectors: 30,
    sectors_total: 100,
    textures: 470,
    textures_total: 900,
    ..RenderLoadReport::default()
  }));

  assert_eq!(shown.title, "Loading all");
  assert!((shown.progress - 0.5 / 7.0).abs() < 1e-6);
  assert_eq!(
    shown.detail,
    "Building the level's collision · Streaming the level: sectors 30 of 100, textures 470 of 900"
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
