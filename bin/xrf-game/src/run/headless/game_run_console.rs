use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::iter;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_game_console::{ConsoleAnswer, ConsoleLine, ConsoleRegistry, ConsoleReply};
use xrf_game_presentation::GameConsoleFlights;
use xrf_game_server::{
  GameFlowStage, GameFollowedLine, GameLoadKind, GameServer, GameServerCommands, GameServerEffect, GameServerFamily,
  GameServerLine, GameServerNotice, GameServerSaves, GameSimulation,
};
use xrf_game_state::GameCommandSource;
use xrf_logging::LogLevels;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_console_plan::GameConsolePlan;
use crate::run::game_exit::GameExit;
use crate::run::game_run::GameRun;
use crate::run::headless::game_headless_server::GameHeadlessServer;

/// Run of console lines against games with no window, renderer, audio, settings or endpoint (`console`).
///
/// It runs the commands of `GameServer<()>`, each line once the game has settled. The output holds only each line after
/// `> ` with its answer; the log goes elsewhere.
///
/// The run ends at `quit`, at the end of input, or at the first line that fails: by its answer, or by a load it started
/// that fails or does not settle. It also ends after the line whose answer no one reads any more, as after `| head -1`,
/// since its input may never end. A command that needs a window answers so. `save`, `saves`, `saves delete` and `load`
/// use the server's saves (`--saves`), with no thumbnail, and without them answer that the run keeps none.
pub(crate) struct GameRunConsole {
  /// Server of the games. It has no view, so a load settles as soon as it ends.
  server: GameServer<()>,
  /// Commands of the server, which `help` lists.
  registry: ConsoleRegistry<GameServerFamily>,
  /// Whole names of the commands that only the windowed game runs, with each group that has no command here (`camera`),
  /// in name order.
  windowed: Vec<String>,
  /// Levels of the process logger, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
  /// Whether the run is a development one, which takes development commands.
  is_development: bool,
  /// Lines answered while the game was paused, whose command the loop has not taken yet; a refusal is only logged.
  followed: Vec<GameFollowedLine>,
  /// Whether the reader of the answers has closed the output.
  is_reader_gone: bool,
}

impl GameRunConsole {
  /// Longest wait for a load to settle; a longer one fails its line. An opening reads the whole tree, which takes a few
  /// seconds.
  const SETTLE_DEADLINE: Duration = Duration::from_secs(120);

  /// Longest wait between two checks for an answer: a reply from the loop wakes no one, and a paused loop publishes no
  /// frame.
  const POLL: Duration = Duration::from_millis(10);

  /// Runs the lines that `plan` names, where `log level` sets `log_levels`, as [`Self::run`] does.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found or the file of lines cannot be opened, and as [`Self::run`] does.
  pub(crate) fn run_plan(
    plan: &GameConsolePlan,
    directories: &GameDirectories,
    log_levels: Arc<LogLevels>,
  ) -> XrfResult<GameExit> {
    let mut server: GameServer<()> = GameHeadlessServer::create(&plan.tree, directories)?;

    if let Some(directory) = &plan.saves {
      server = server.with_saves(GameServerSaves::new(directory.clone()));
    }

    Self::new(server, log_levels, plan.is_development).run_input(plan.file.as_deref())
  }

  /// Creates the run over `server`'s games. `log level` sets `log_levels`, and `is_development` allows development
  /// commands.
  pub(crate) fn new(server: GameServer<()>, log_levels: Arc<LogLevels>, is_development: bool) -> Self {
    let registry: ConsoleRegistry<GameServerFamily> = GameServerCommands::create();
    let windowed: Vec<String> = Self::list_windowed(&registry, &log_levels);

    Self {
      server,
      registry,
      windowed,
      log_levels,
      is_development,
      followed: Vec::new(),
      is_reader_gone: false,
    }
  }

  /// Runs the lines of `file`, or of standard input, answering on standard output, as [`Self::run`] does.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, and as [`Self::run`] does.
  fn run_input(self, file: Option<&Path>) -> XrfResult<GameExit> {
    let output: &mut io::StdoutLock<'static> = &mut io::stdout().lock();

    match file {
      Some(file) => {
        let opened: File = File::open(file).map_err(|error| {
          XrfError::io(
            format!("the console lines '{}' cannot be read: {error}", file.display()),
            error.kind(),
          )
        })?;

        self.run(BufReader::new(opened), output)
      }
      None => self.run(io::stdin().lock(), output),
    }
  }

  /// Runs every line of `input` except blank ones and writes each with its answer to `output`, until `quit`, a line
  /// that fails, a closed `output` or the end of input. It then stops the game and joins its loop.
  ///
  /// # Errors
  ///
  /// Returns an error when the input cannot be read, the output cannot be written for another reason than
  /// being closed, or the game's loop did not start or stopped stepping (`GameServer::pump`).
  pub(crate) fn run(mut self, input: impl BufRead, output: &mut impl Write) -> XrfResult<GameExit> {
    let ended: XrfResult<GameExit> = self.run_lines(input, output);

    self.server.stop();
    self.settle_followed();

    ended
  }

  /// Runs the lines of `input` as [`Self::run`] does, without stopping the game.
  fn run_lines(&mut self, input: impl BufRead, output: &mut impl Write) -> XrfResult<GameExit> {
    for line in input.lines() {
      let line: String = line?;
      let text: &str = line.trim();

      if text.is_empty() {
        continue;
      }

      if let Some(end) = self.run_line(text, output)? {
        return Ok(end);
      }
    }

    Ok(GameExit::new(GameExit::SUCCESS_CODE, "the console's input ended"))
  }

  /// Runs line `text` on the settled game: applies its effects, writes the line and its answer, then waits until the
  /// game settles again and writes the reason of each failed load. Returns the run's end at `quit`, a failed line or
  /// a closed `output`, else `None`.
  fn run_line(&mut self, text: &str, output: &mut impl Write) -> XrfResult<Option<GameExit>> {
    let mut effects: Vec<GameServerEffect> = Vec::new();
    let reply: ConsoleReply = match self.find_windowed(text) {
      Some(name) => ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{name}' needs a window; this run has none"
      ))),
      None => {
        let simulation: Option<&GameSimulation> = self.server.get_simulation();

        self.registry.execute(
          &mut GameServerLine {
            source: GameCommandSource::Console,
            game: simulation.map(GameSimulation::lend_console),
            saves: self.server.get_saves(),
            frame: None,
            is_development: self.is_development,
            is_played: self.server.get_stage() == GameFlowStage::Playing,
            is_loading: self.server.is_loading(),
            levels: simulation.map(GameSimulation::list_level_names).unwrap_or_default(),
            log_levels: &self.log_levels,
            effects: &mut effects,
          },
          text,
        )
      }
    };
    let mut is_quit: bool = false;

    for effect in effects {
      match self.server.apply(effect) {
        Some(GameServerEffect::Quit) => is_quit = true,
        Some(GameServerEffect::Follow { outcome }) => self.followed.push(GameFollowedLine::new(text, outcome)),
        // The server applied these itself.
        Some(
          GameServerEffect::Start { .. }
          | GameServerEffect::Stop
          | GameServerEffect::JumpToLevel { .. }
          | GameServerEffect::PreloadLevel { .. },
        )
        | None => {}
      }
    }

    let mut failures: Vec<String> = Vec::new();
    let answer: ConsoleAnswer = self.wait_answer(reply, &mut failures)?;

    let echo: String = format!("> {text}");

    self.write_lines(output, iter::once(&echo).chain(&answer.lines))?;

    if !is_quit {
      self.settle(&mut failures)?;
    }

    self.settle_followed();

    self.write_lines(output, &failures)?;

    Ok(if answer.is_failed || !failures.is_empty() {
      Some(GameExit::new(
        GameExit::FAILURE_CODE,
        format!("the console line '{text}' failed"),
      ))
    } else if is_quit {
      Some(GameExit::new(GameExit::SUCCESS_CODE, "`quit` from the console's input"))
    } else if self.is_reader_gone {
      Some(GameExit::new(
        GameExit::SUCCESS_CODE,
        "the reader of the console's answers is gone",
      ))
    } else {
      None
    })
  }

  /// Writes `lines` to `output` at once, or notes that its reader is gone.
  ///
  /// # Errors
  ///
  /// Returns an error when `output` cannot be written for another reason.
  fn write_lines<'a>(&mut self, output: &mut impl Write, lines: impl IntoIterator<Item = &'a String>) -> XrfResult<()> {
    let written: io::Result<()> = lines
      .into_iter()
      .try_for_each(|line| writeln!(output, "{line}"))
      .and_then(|()| output.flush());

    match written {
      Err(error) if error.kind() == ErrorKind::BrokenPipe => self.is_reader_gone = true,
      written => written?,
    }

    Ok(())
  }

  /// Polls the followed lines, which log a refusal, and drops those whose command was taken, refused or lost.
  fn settle_followed(&mut self) {
    let now: Instant = Instant::now();

    self.followed.retain_mut(|line| line.poll(now).is_pending());
  }

  /// Waits for `reply` until the console's answer deadline, pumping the server and adding each load's failure to
  /// `failures`.
  ///
  /// # Errors
  ///
  /// Returns the server's error (`GameServer::pump`).
  fn wait_answer(&mut self, reply: ConsoleReply, failures: &mut Vec<String>) -> XrfResult<ConsoleAnswer> {
    let mut reply: ConsoleReply = GameConsoleFlights::with_deadline(reply, Instant::now());

    loop {
      if let Some(answer) = reply.try_answer(Instant::now()) {
        return Ok(answer.clone());
      }

      self.pump(failures)?;
    }
  }

  /// Pumps the server until no load runs. `failures` receives each load's failure, and a load not settled within
  /// [`Self::SETTLE_DEADLINE`].
  ///
  /// # Errors
  ///
  /// Returns the server's error (`GameServer::pump`).
  fn settle(&mut self, failures: &mut Vec<String>) -> XrfResult<()> {
    let deadline: Instant = Instant::now() + Self::SETTLE_DEADLINE;

    while self.server.is_loading() {
      if Instant::now() >= deadline {
        failures.push(format!(
          "The game did not settle in {} s",
          Self::SETTLE_DEADLINE.as_secs()
        ));

        break;
      }

      self.pump(failures)?;
    }

    Ok(())
  }

  /// Waits up to [`Self::POLL`] for the server's news, then pumps the server. `failures` receives the reason of each
  /// failed load, except of a save loaded in place, whose line answers it.
  ///
  /// # Errors
  ///
  /// Returns the server's error (`GameServer::pump`).
  fn pump(&mut self, failures: &mut Vec<String>) -> XrfResult<()> {
    self.server.wait(Self::POLL);
    self.server.pump()?;

    for notice in self.server.take_notices() {
      if let GameServerNotice::Failed {
        kind: GameLoadKind::Opening | GameLoadKind::Travel | GameLoadKind::SeamlessTravel,
        failure,
        ..
      } = notice
      {
        failures.push(failure);
      }
    }

    Ok(())
  }

  /// Returns the whole name of the window-only command, or group of them, that line `text` names; `None` for any other
  /// line.
  fn find_windowed(&self, text: &str) -> Option<&str> {
    if self.registry.find_availability(text).is_some() {
      return None;
    }

    let line: ConsoleLine<'_> = ConsoleLine::parse(text)?;
    let verb: Option<String> = line
      .argument
      .and_then(|argument| argument.split_whitespace().next())
      .map(|verb| format!("{} {verb}", line.name));

    [verb.as_deref(), Some(line.name)]
      .into_iter()
      .flatten()
      .find_map(|name| self.windowed.iter().find(|windowed| *windowed == name))
      .map(String::as_str)
  }

  /// Lists the whole names of the windowed game's commands (`GameRun::create_console`) that `registry` lacks, with each
  /// group that has no command in `registry`, in name order.
  fn list_windowed(registry: &ConsoleRegistry<GameServerFamily>, log_levels: &Arc<LogLevels>) -> Vec<String> {
    let served: Vec<String> = registry
      .list_infos()
      .iter()
      .map(|info| info.signature.format_name())
      .collect();
    let mut windowed: Vec<String> = GameRun::create_console(Arc::clone(log_levels))
      .list_infos()
      .iter()
      .map(|info| info.signature.format_name())
      .filter(|name| !served.contains(name))
      .collect();
    let groups: Vec<String> = windowed
      .iter()
      .filter_map(|name| name.split_once(' '))
      .map(|(group, _)| group)
      .filter(|group| !served.iter().any(|name| name.split_whitespace().next() == Some(*group)))
      .map(String::from)
      .collect();

    windowed.extend(groups);
    windowed.sort();
    windowed.dedup();

    windowed
  }
}
