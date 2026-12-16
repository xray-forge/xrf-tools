use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_stage_state::GameLoadStageState;

#[test]
fn counts_each_stage_an_equal_share_and_a_running_one_its_fraction() {
  let progress: GameLoadProgress = GameLoadProgress::new(&[
    GameLoadStage::Tree,
    GameLoadStage::Game,
    GameLoadStage::Level,
    GameLoadStage::Physics,
  ]);

  assert_eq!(progress.list_shares(), [0.0; 4]);

  progress.run(GameLoadStage::Tree, || ());
  progress.begin(GameLoadStage::Level);
  progress.begin(GameLoadStage::Physics);
  // A stage this load does not take changes nothing.
  progress.finish(GameLoadStage::Spawn);

  assert_eq!(progress.list_shares(), [1.0, 0.0, 0.0, 0.0]);
  assert_eq!(
    progress.list_running(),
    vec![GameLoadStage::Level, GameLoadStage::Physics]
  );
  assert!(!progress.is_done());

  for stage in [GameLoadStage::Game, GameLoadStage::Level, GameLoadStage::Physics] {
    progress.finish(stage);
  }

  assert!(progress.is_done());
  assert_eq!(progress.list_shares(), [1.0; 4]);

  let mut streaming: GameLoadStageState = GameLoadStageState::default();

  streaming.advance(0.5);
  assert!(
    (streaming.get_share() - 0.5).abs() < 1e-6,
    "a running stage counts its fraction"
  );
  streaming.advance(1.5);
  assert!((streaming.get_share() - 1.0).abs() < 1e-6, "clamped to the whole stage");
}

#[test]
fn lists_the_tree_stage_only_for_the_runs_first_load() {
  assert_eq!(
    GameLoadStage::list(true),
    [
      GameLoadStage::Tree,
      GameLoadStage::Spawn,
      GameLoadStage::Game,
      GameLoadStage::Level,
      GameLoadStage::Physics,
    ]
  );
  assert_eq!(
    GameLoadStage::list(false),
    [
      GameLoadStage::Spawn,
      GameLoadStage::Game,
      GameLoadStage::Level,
      GameLoadStage::Physics,
    ]
  );
}

#[test]
fn lists_a_level_changes_collision_only_when_the_game_enters_it() {
  assert_eq!(
    GameLoadStage::list_travel(true),
    [GameLoadStage::Level, GameLoadStage::Physics]
  );
  assert_eq!(
    GameLoadStage::list_travel(false),
    [GameLoadStage::Level],
    "a replay entered it already"
  );
}
