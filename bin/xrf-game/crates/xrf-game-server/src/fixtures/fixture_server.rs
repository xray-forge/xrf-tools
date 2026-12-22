use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_command::{CommandDeclaration, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopPace, LoopSession};
use xrf_game_save::{
  SaveBuild, SaveCompression, SaveFile, SaveHeader, SaveLevel, SaveMoment, SaveName, SaveOrigin, SavePlayer, SaveSlot,
  SaveStore,
};
use xrf_game_state::fixtures::fixture_states::{start_loop, state};
use xrf_game_state::{GameCommand, GameState};
use xrf_logging::{LogFilter, LogLevels};
use xrf_testing::GeneratedResources;

use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_game::GameServerGame;
use crate::console::game_server_line::GameServerLine;
use crate::fixtures::fixture_saves::save_context;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_proof::GameSaveProof;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_load_report::GameSaveLoadReport;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
pub const WAIT: Duration = Duration::from_secs(5);

/// A test game run with no window, as play runs one for the server's commands: its loop while a game runs, with the
/// A-Life history and the save context kept beside it, and its saves, in a development run. Its default runs no game
/// and keeps no saves.
#[derive(Default)]
pub struct GameServerFixture {
  /// The running game's loop; `None` while no game runs.
  pub game: Option<GameLoop<GameState>>,
  /// A-Life events kept since the game began, as the simulation keeps them from the loop.
  pub(crate) alife_history: GameAlifeHistory,
  /// The running game's context its saves are written in; `None` while no game runs.
  pub(crate) save_context: Option<Arc<GameSaveContext>>,
  /// The run's saves; `None` while it keeps none.
  pub saves: Option<GameServerSaves>,
}

impl GameServerFixture {
  /// Creates the fixture over the test field stepped by a loop in `session`.
  pub fn running(session: LoopSession<GameState>) -> Self {
    Self::over(state(), session)
  }

  /// Creates the fixture over `state` stepped by a loop in `session`.
  pub(crate) fn over(state: GameState, session: LoopSession<GameState>) -> Self {
    Self {
      save_context: Some(Arc::new(save_context(&state.static_data))),
      game: Some(start_loop(state, session)),
      ..Self::default()
    }
  }

  /// Keeps the run's saves in the directory `name` ([`saves_directory`]).
  pub fn with_saves(mut self, name: &str) -> Self {
    self.saves = Some(GameServerSaves::new(saves_directory(name)));
    self
  }

  /// Answers each load whose save was read since the last call, as a server putting it in place does: loaded at tick 0,
  /// its digest proven, with nothing put in place.
  pub fn answer_loads(&self) {
    for GameSaveRead { name, reply, .. } in self.saves.iter().flat_map(GameServerSaves::take_reads) {
      reply
        .send(Ok(GameLoadOutcome::Loaded(GameSaveLoadReport {
          name,
          tick: 0,
          differences: Vec::new(),
          notes: Vec::new(),
          proof: GameSaveProof::Proven,
          backup_reason: None,
        })))
        .expect("the load's asker awaits it");
    }
  }

  /// Returns whether a game is played: one runs.
  pub fn is_played(&self) -> bool {
    self.game.is_some()
  }

  /// Returns the test graph's levels while a game runs, as play lends them.
  pub fn list_levels(&self) -> Vec<String> {
    if self.is_played() {
      vec![String::from("shore"), String::from("hilltop")]
    } else {
      Vec::new()
    }
  }

  /// Lends the running game to one line; `None` while no game runs.
  pub fn lend_game(&self) -> Option<GameServerGame<'_>> {
    self
      .game
      .as_ref()
      .zip(self.save_context.as_ref())
      .map(|(game_loop, save_context)| GameServerGame {
        game_loop,
        alife_history: &self.alife_history,
        save_context,
      })
  }

  /// Lends one line of the server's commands the running game, `log_levels` and `effects`, which collect what the line
  /// asks of play.
  pub(crate) fn lend<'a>(
    &'a self,
    log_levels: &'a LogLevels,
    effects: &'a mut Vec<GameServerEffect>,
  ) -> GameServerLine<'a> {
    GameServerLine {
      game: self.lend_game(),
      saves: self.saves.as_ref(),
      frame: None,
      is_development: true,
      is_played: self.is_played(),
      is_loading: false,
      levels: self.list_levels(),
      log_levels,
      effects,
    }
  }

  /// Sends `command` to the running game as a console line does, answering `done` once taken.
  pub fn send(&self, command: GameCommand, done: &str) -> ConsoleReply {
    let log_levels: LogLevels = LogLevels::new(LogFilter::without_directives());
    let mut effects: Vec<GameServerEffect> = Vec::new();

    self.lend(&log_levels, &mut effects).send(command, done)
  }

  /// Returns the running loop.
  pub fn get_loop(&self) -> &GameLoop<GameState> {
    self.game.as_ref().expect("a game runs")
  }

  /// Reads the running loop tick between two ticks.
  pub fn read_tick(&self) -> u64 {
    self
      .get_loop()
      .snapshot(|stepper| stepper.get_time().tick)
      .recv_timeout(WAIT)
      .expect("the loop answers")
  }

  /// Returns the published pace of the running loop.
  pub fn read_pace(&self) -> LoopPace {
    self.get_loop().get_snapshots().get_pace()
  }

  /// Waits until the running loop stands still and returns its tick.
  pub fn wait_still(&self) -> u64 {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      if let LoopPace::Paused { tick, .. } = self.read_pace() {
        return tick;
      }

      assert!(Instant::now() < deadline, "the loop never stood still");
      std::thread::sleep(Duration::from_millis(1));
    }
  }

  /// Waits until the running loop publishes its first frame, which the player's reads and the actor view read.
  pub fn wait_frame(&self) {
    let deadline: Instant = Instant::now() + WAIT;

    while self.get_loop().get_snapshots().get_latest().is_none() {
      assert!(Instant::now() < deadline, "the loop never published a frame");
      std::thread::sleep(Duration::from_millis(1));
    }
  }
}

/// Returns the directory `name` of saves, under this test run's own generated resources, so no earlier run's saves
/// are in it; nothing is made, the first save written making it, and a store lists an absent one as holding none.
pub fn saves_directory(name: &str) -> PathBuf {
  GeneratedResources::path(&format!("game/saves-{name}"))
}

/// Writes the save named `name` into the saves of `directory`, in the slot the store gives it: one of spawn `all` on
/// Shore, written at `written_unix_ms`, with no thumbnail and an empty body, so it lists and reads but puts nothing
/// in place. Returns its file.
pub fn write_save(directory: &Path, name: &str, written_unix_ms: u64) -> PathBuf {
  let store: SaveStore = SaveStore::new(directory.to_path_buf());
  let file: SaveFile = SaveFile {
    header: SaveHeader {
      name: String::from(name),
      origin: SaveOrigin {
        build: SaveBuild {
          version: String::from("0.1.0"),
          commit: None,
          is_dirty: false,
        },
        spawn: String::from("all"),
        level: SaveLevel {
          name: String::from("shore"),
          identity: 0,
        },
        key_spaces: Vec::new(),
      },
      moment: SaveMoment {
        tick: 40,
        game_ms: 0,
        time_of_day_s: 9.0 * 3600.0,
        written_unix_ms,
      },
      player: SavePlayer {
        name: String::new(),
        health: 1.0,
      },
      seed: 0,
      parts: Vec::new(),
      migrations: Vec::new(),
      digest: 0,
    },
    thumbnail: Vec::new(),
    body: Vec::new(),
  };
  let slot: SaveSlot = store
    .find_slot(&SaveName::new(name).expect("a save's name"))
    .expect("a slot");

  store
    .write(&slot, &file.encode(SaveCompression::DEFAULT).expect("the save encodes"))
    .expect("the save is written")
}

/// Polls `reply` until answered, as play does each frame, failing after [`WAIT`].
pub fn wait_line(reply: &mut ConsoleReply) -> ConsoleAnswer {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(answer) = reply.try_answer(Instant::now()) {
      return answer.clone();
    }

    assert!(Instant::now() < deadline, "the reply never came");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Builds `C`'s line with `arguments` as the tools do, then reads the words after its name back against its signature
/// into its arguments, which are `arguments` again.
pub fn read_back<C: CommandDeclaration>(arguments: &C::Arguments)
where
  C::Arguments: Debug + PartialEq,
{
  let line: String = C::create_line(arguments).expect("a line in its bounds");
  let name: String = C::signature().format_name();
  let words: &str = line
    .strip_prefix(name.as_str())
    .unwrap_or_else(|| panic!("'{line}' starts with {name}"));
  let values: CommandValues = CommandValues::read_words(&C::signature(), words)
    .unwrap_or_else(|refusal| panic!("'{line}' is refused: {refusal}"));

  assert_eq!(&C::read_arguments(&values).expect("its arguments"), arguments, "{line}");
}
