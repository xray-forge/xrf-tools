use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopClock, LoopCommandLog, LoopSession, LoopStepper, LoopWitness};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_renderer::RenderSceneId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundMusicReport, WorldSoundReport};

use crate::console::game_console::GameConsole;
use crate::console::lent::game_console_game::GameConsoleGame;
use crate::console::lent::game_console_music::GameConsoleMusic;
use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::developer::game_panels::GamePanels;
use crate::input::game_window_input::GameWindowInput;
use crate::render::game_frame_times::GameFrameTimes;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{ACTOR_VIEW, StillView, console, state};
use crate::weather::game_weather::GameWeather;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// A level whose music is as `music` says, none before its sounds are read, keeping what it is asked to play.
struct MusicView {
  music: Option<WorldSoundMusicReport>,
  played: RefCell<Vec<WorldMusicCommand>>,
}

impl MusicView {
  /// A level with two tracks, the first playing as the schedule picked it.
  fn playing() -> Self {
    Self {
      music: Some(WorldSoundMusicReport {
        track: Some(String::from("music\\zaton_1")),
        position: Duration::from_secs(72),
        length: Duration::from_secs(180),
        wait: Duration::ZERO,
        chosen: None,
        tracks: vec![String::from("music\\zaton_1"), String::from("music\\zaton_2")],
      }),
      played: RefCell::default(),
    }
  }
}

impl GameSoundView for MusicView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    Some(WorldSceneSound {
      scene: RenderSceneId(1),
      report: WorldSoundReport {
        music: self.music.clone(),
        ..WorldSoundReport::default()
      },
    })
  }

  fn play_music(&self, command: &WorldMusicCommand) -> bool {
    self.played.borrow_mut().push(command.clone());
    self.music.is_some()
  }
}

/// Counts the commands each tick takes, as a recording writes them.
struct CommandCount(Arc<AtomicUsize>);

impl LoopWitness<GameState> for CommandCount {
  fn see_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.0.fetch_add(commands.len(), Ordering::Relaxed);
  }

  fn see_step(&mut self, _: &LoopStepper<GameState>) {}
}

/// The console with a game stepped by a loop in `session` running, its music through `view`, or with none running.
struct Played {
  store: GameSettingsStore,
  console: GameConsole,
  panels: GamePanels,
  game: Option<GameLoop<GameState>>,
  weather: GameWeather,
  frame_times: Mutex<GameFrameTimes>,
}

impl Played {
  fn new(session: Option<LoopSession<GameState>>) -> Self {
    let game: Option<GameLoop<GameState>> = session.map(|session| {
      let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

      GameLoop::start(LoopStepper::new(clock.get_step(), state()), clock, session).expect("the loop starts")
    });

    Self {
      store: GameSettingsStore::new(GameSettings::default(), Vec::new()),
      console: console(),
      panels: GamePanels::default(),
      game,
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  /// Runs `line` with the music lent through `view`, which answers at once.
  fn run(&mut self, view: &dyn GameSoundView, line: &str) -> ConsoleAnswer {
    let weather: &mut GameWeather = &mut self.weather;
    let frame_times: &Mutex<GameFrameTimes> = &self.frame_times;
    let game: Option<GameConsoleGame<'_>> = self.game.as_ref().map(|game_loop| GameConsoleGame {
      game_loop,
      weather: GameConsoleWeather {
        weather,
        view: &StillView,
      },
      music: GameConsoleMusic { view },
      frame_times,
      viewpoint: &ACTOR_VIEW,
    });

    match self.console.execute(
      &mut self.store,
      &mut self.panels,
      &mut GameWindowInput::default(),
      game,
      line,
    ) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }
}

fn lines(answer: &ConsoleAnswer) -> Vec<&str> {
  answer.lines.iter().map(String::as_str).collect()
}

#[test]
fn says_what_plays_and_lists_the_levels_tracks() {
  let view: MusicView = MusicView::playing();
  let mut played: Played = Played::new(Some(LoopSession::default()));

  assert_eq!(
    lines(&played.run(&view, "music")),
    [
      "Track music\\zaton_1 at 1:12 of 3:00",
      "Picked by the schedule from 2 tracks"
    ]
  );
  assert_eq!(
    lines(&played.run(&view, "music_list")),
    ["music\\zaton_1", "music\\zaton_2"]
  );
}

#[test]
fn plays_a_track_by_its_name_and_hands_the_music_back_to_the_schedule_with_auto() {
  let view: MusicView = MusicView::playing();
  let mut played: Played = Played::new(Some(LoopSession::default()));

  assert_eq!(
    lines(&played.run(&view, "set_music MUSIC\\zaton_2")),
    ["Music music\\zaton_2 plays, again each time it ends, until set_music auto"]
  );
  assert_eq!(
    lines(&played.run(&view, "set_music auto")),
    ["Music back to the level's schedule"]
  );
  assert_eq!(
    *view.played.borrow(),
    [
      WorldMusicCommand::Play {
        track: String::from("music\\zaton_2")
      },
      WorldMusicCommand::Schedule
    ],
    "the track by the level's own spelling"
  );
}

#[test]
fn refuses_a_track_the_level_has_not_no_track_no_level_and_no_game() {
  let view: MusicView = MusicView::playing();
  let unread: MusicView = MusicView {
    music: None,
    played: RefCell::default(),
  };
  let mut played: Played = Played::new(Some(LoopSession::default()));
  let refusal = |answer: ConsoleAnswer| {
    assert!(answer.is_failed, "{answer:?}");
    answer.lines.join(" ")
  };

  assert_eq!(
    refusal(played.run(&view, "set_music zaton_9")),
    "The level has no music track 'zaton_9': music_list names them"
  );
  assert!(refusal(played.run(&view, "set_music")).starts_with("Name a track, or auto"));
  assert_eq!(
    refusal(played.run(&unread, "set_music auto")),
    "The level's sounds are not read yet"
  );
  assert_eq!(
    refusal(played.run(&StillView, "music")),
    "No level shown: no music plays"
  );
  assert!(view.played.borrow().is_empty(), "nothing refused reaches the world");

  let mut none: Played = Played::new(None);

  assert_eq!(
    refusal(none.run(&view, "music_list")),
    "No game runs yet: the level is still opening"
  );
}

#[test]
fn plays_a_track_while_a_replay_lets_live_commands_go_and_sends_the_loop_nothing_to_record() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();
  let seen: Arc<AtomicUsize> = Arc::default();

  log.end_at(1_000_000);

  let view: MusicView = MusicView::playing();
  let mut played: Played = Played::new(Some(LoopSession {
    replay: Some(log),
    witness: Some(Box::new(CommandCount(Arc::clone(&seen)))),
    ..LoopSession::default()
  }));

  assert!(
    played.run(&view, "noclip").is_failed,
    "a live command is let go while the replay plays"
  );
  assert!(!played.run(&view, "set_music music\\zaton_2").is_failed);
  assert!(!played.run(&view, "set_music auto").is_failed);

  // Some ticks pass, each seen by the witness a recording writes through.
  let game: &GameLoop<GameState> = played.game.as_ref().expect("a game runs");
  let from: u64 = game
    .snapshot(|stepper| stepper.get_time().tick)
    .recv_timeout(WAIT)
    .expect("the loop answers");
  let deadline: Instant = Instant::now() + WAIT;

  while game
    .snapshot(|stepper| stepper.get_time().tick)
    .recv_timeout(WAIT)
    .expect("the loop answers")
    < from + 5
  {
    assert!(Instant::now() < deadline, "the loop never stepped");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(seen.load(Ordering::Relaxed), 0, "no music command reached the loop");
  assert_eq!(view.played.borrow().len(), 2);
}
