use std::time::{Duration, Instant};

use xrf_game_developer::{DeveloperAlife, DeveloperAnswerAge};
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};

use crate::developer::game_alife_panel::GameAlifePanel;
use crate::state::game_state::GameState;
use crate::tests::fixtures::state;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

#[test]
fn waits_while_no_game_runs() {
  let mut panel: GameAlifePanel = GameAlifePanel::default();
  let mut alife: DeveloperAlife = DeveloperAlife::default();

  panel.fill(&mut alife, None, Instant::now());

  assert_eq!(alife.answer, DeveloperAnswerAge::Waiting);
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
  let mut alife: DeveloperAlife = DeveloperAlife::default();
  let deadline: Instant = Instant::now() + WAIT;

  // Filled as the layer is built, until a read the loop answered after its first update shows.
  while alife
    .update
    .first()
    .is_none_or(|line| !line.starts_with("The switch at tick"))
  {
    assert!(Instant::now() < deadline, "no answer came");
    panel.fill(&mut alife, Some(&game), Instant::now());
    std::thread::sleep(Duration::from_millis(5));
  }

  assert!(matches!(alife.answer, DeveloperAnswerAge::Answered { .. }));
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
}
