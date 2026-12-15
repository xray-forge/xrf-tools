use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_game_devtools::{DevtoolsAlife, DevtoolsAlifeRequest, DevtoolsAnswerAge};
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::state;

use crate::render::game_frame_times::GameFrameTimes;
use crate::tests::fixtures::create_lent;
use crate::tools::devtools::game_alife_panel::GameAlifePanel;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Fills `panel` as a build would now, with `game_loop` running or none.
fn fill(panel: &mut GameAlifePanel, game_loop: Option<&GameLoop<GameState>>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    game_loop,
    ..create_lent(&store, &frame_times)
  });
}

#[test]
fn waits_while_no_game_runs() {
  let mut panel: GameAlifePanel = GameAlifePanel::default();

  fill(&mut panel, None);

  let alife: &mut DevtoolsAlife = panel.get_view_mut().get_alife_mut();

  assert_eq!(alife.answer, DevtoolsAnswerAge::Waiting);
  assert!(alife.status.is_empty());
}

#[test]
fn shows_the_running_games_answer_as_lines_and_tables_and_its_age() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession::default(),
  )
  .expect("a loop");
  let mut panel: GameAlifePanel = GameAlifePanel::default();
  let deadline: Instant = Instant::now() + WAIT;

  // Filled as the layer is built, until a read the loop answered after its first update shows.
  while panel
    .get_view_mut()
    .get_alife_mut()
    .update
    .first()
    .is_none_or(|line| !line.starts_with("The switch at tick"))
  {
    assert!(Instant::now() < deadline, "no answer came");
    fill(&mut panel, Some(&game));
    std::thread::sleep(Duration::from_millis(5));
  }

  let alife: &mut DevtoolsAlife = panel.get_view_mut().get_alife_mut();

  assert!(matches!(alife.answer, DevtoolsAnswerAge::Answered { .. }));
  assert!(alife.status[0].starts_with("51 objects, "), "{:?}", alife.status);
  assert!(
    alife.update[1].starts_with("The schedule at tick "),
    "{:?}",
    alife.update
  );
  assert_eq!(alife.unmeasured, None);
  assert_eq!(
    alife.objects.get_rows()[0][1..3],
    [String::from("stalker"), String::from("stalker_0")],
    "the nearest online object first, the player left out"
  );
  assert!(alife.objects.format_lines()[0].starts_with("id  section  name"));
  assert!(alife.objects.format_lines()[0].ends_with("m  since"));
  assert!(alife.squads.is_empty(), "the field holds no squad");

  // A row clicked asks the console to inspect the object it was made from; a row the lists lack asks nothing.
  alife.ask(DevtoolsAlifeRequest::Object(1));
  alife.ask(DevtoolsAlifeRequest::Squad(0));

  assert_eq!(
    panel.take_asks(),
    [GamePanelAsk::Console(String::from("inspect 1"))],
    "stalker_1, the second nearest"
  );
  assert!(panel.take_asks().is_empty(), "taken once");
}
