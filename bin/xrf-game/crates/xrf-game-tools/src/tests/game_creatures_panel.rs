use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsCreatures};
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};
use xrf_game_presentation::GameFrameTimes;
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::fixtures::fixture_states::{follow_patrol, patrol_state};
use xrf_game_state::{GameCommand, GameState, GameWorldCommand};

use crate::devtools::game_creatures_panel::GameCreaturesPanel;
use crate::devtools::game_panel_ask::GamePanelAsk;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::devtools::game_path_list::GamePathList;
use crate::tests::fixtures::create_lent;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Fills `panel` as a build would now, with `game_loop` running or none.
fn fill(panel: &mut GameCreaturesPanel<GamePathList>, game_loop: Option<&GameLoop<GameState>>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    game_loop,
    ..create_lent(&store, &frame_times)
  });
}

#[test]
fn waits_while_no_game_runs() {
  let mut panel: GameCreaturesPanel<GamePathList> = GameCreaturesPanel::default();

  fill(&mut panel, None);

  let paths: &mut DevtoolsCreatures = panel.get_view_mut().get_creatures_mut();

  assert_eq!(paths.answer, DevtoolsAnswerAge::Waiting);
  assert!(paths.summary.is_empty() && paths.nearest.is_empty());
}

#[test]
fn shows_the_running_games_walkers_and_inspects_the_one_of_a_row_clicked() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(clock.get_step(), patrol_state());

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");

  let game: GameLoop<GameState> = GameLoop::start(stepper, clock, LoopSession::default()).expect("a loop");
  let mut panel: GameCreaturesPanel<GamePathList> = GameCreaturesPanel::default();
  let deadline: Instant = Instant::now() + WAIT;

  while panel.get_view_mut().get_creatures_mut().nearest.is_empty() {
    assert!(Instant::now() < deadline, "no answer came");
    fill(&mut panel, Some(&game));
    std::thread::sleep(Duration::from_millis(5));
  }

  let paths: &mut DevtoolsCreatures = panel.get_view_mut().get_creatures_mut();
  let row: Vec<String> = paths.nearest.get_rows()[0].clone();

  assert!(matches!(paths.answer, DevtoolsAnswerAge::Answered { .. }));
  assert!(paths.summary[0].starts_with("1 walking, "), "{:?}", paths.summary);
  assert_eq!(row[2..4], [String::from("patrol"), String::from("walking")]);

  paths.ask(0);
  paths.ask(1);

  assert_eq!(
    panel.take_asks(),
    [GamePanelAsk::Console(format!("inspect {}", row[0]))],
    "a row the table lacks asks nothing"
  );
}
