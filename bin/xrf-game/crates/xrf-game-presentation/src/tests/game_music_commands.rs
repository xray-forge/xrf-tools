use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopClock, LoopCommandLog, LoopSession, LoopStepper};
use xrf_game_server::GameServerGame;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::fixtures::fixture_states::{CommandCount, state};
use xrf_game_state::{GameCommand, GameState};
use xrf_renderer_contract::RenderSceneId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundMusicReport, WorldSoundReport};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::{ACTOR_VIEW, NOTHING_TOLD, lend_play};
use crate::fixtures::fixture_presentation::StubView;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::render::game_frame_times::GameFrameTimes;
use crate::sound::game_sound_view::GameSoundView;
use crate::tests::fixtures::console;
use crate::weather::game_weather::GameWeather;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Level double with `music`, none before its sounds are read, keeping what it is asked to play.
struct MusicView {
  music: Option<WorldSoundMusicReport>,
  played: RefCell<Vec<WorldMusicCommand>>,
}

impl MusicView {
  /// Creates a level with two tracks, the first playing as scheduled.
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

/// Console with a game stepped in `session` playing music through `view`, or with no game.
struct Played {
  store: GameSettingsStore,
  console: GameConsole,
  extensions: GameExtensions,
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
      extensions: GameExtensions::default(),
      game,
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  /// Runs `line` with music lent through `view`, answering at once.
  fn run(&mut self, view: &dyn GameSoundView, line: &str) -> ConsoleAnswer {
    let weather: &mut GameWeather = &mut self.weather;
    let frame_times: &Mutex<GameFrameTimes> = &self.frame_times;
    let game: Option<GameConsoleGame<'_>> = self.game.as_ref().map(|game_loop| GameConsoleGame {
      server: GameServerGame {
        game_loop,
        alife_history: &NOTHING_TOLD,
      },
      weather: GameConsoleWeather {
        weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view },
      frame_times,
      camera_manager: &ACTOR_VIEW,
    });

    match self.console.execute(
      lend_play(&mut self.store, &mut self.extensions, &mut GameWindowInput::default()),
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
    lines(&played.run(&view, "music list")),
    ["music\\zaton_1", "music\\zaton_2"]
  );
}

#[test]
fn plays_a_track_by_its_name_and_hands_the_music_back_to_the_schedule_with_auto() {
  let view: MusicView = MusicView::playing();
  let mut played: Played = Played::new(Some(LoopSession::default()));

  assert_eq!(
    lines(&played.run(&view, "music set MUSIC\\zaton_2")),
    ["Music music\\zaton_2 plays, again each time it ends, until music set auto"]
  );
  assert_eq!(
    lines(&played.run(&view, "music set auto")),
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
    refusal(played.run(&view, "music set zaton_9")),
    "The level has no music track 'zaton_9': music list names them"
  );
  assert_eq!(
    refusal(played.run(&view, "music set")),
    "music set needs its track: music set <track>|auto"
  );
  assert_eq!(
    refusal(played.run(&unread, "music set auto")),
    "The level's sounds are not read yet"
  );
  assert_eq!(
    refusal(played.run(&StubView, "music")),
    "No level shown: no music plays"
  );
  assert!(view.played.borrow().is_empty(), "nothing refused reaches the world");

  let mut none: Played = Played::new(None);

  assert_eq!(
    refusal(none.run(&view, "music list")),
    "No game runs: wait for the one opening, or start one with 'start <spawn>'"
  );
}

#[test]
fn plays_a_track_while_a_replay_lets_live_commands_go_and_sends_the_loop_nothing_to_record() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();
  let seen: Arc<AtomicUsize> = Arc::default();

  log.end_at(1_000_000);

  let view: MusicView = MusicView::playing();
  let mut played: Played = Played::new(Some(LoopSession {
    replay: Some(log.into()),
    observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
    ..LoopSession::default()
  }));

  assert!(
    played.run(&view, "noclip").is_failed,
    "a live command is let go while the replay plays"
  );
  assert!(!played.run(&view, "music set music\\zaton_2").is_failed);
  assert!(!played.run(&view, "music set auto").is_failed);

  // Some ticks pass, each seen by the observer a recording writes through.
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
