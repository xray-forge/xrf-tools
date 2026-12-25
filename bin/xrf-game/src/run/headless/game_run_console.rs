use std::io::{self, BufRead, BufReader, Write};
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
use xrf_logging::LogLevels;

use crate::directories::game_directories::GameDirectories;
use crate::launch::game_console_plan::GameConsolePlan;
use crate::run::game_exit::GameExit;
use crate::run::game_run::GameRun;
use crate::run::headless::game_headless_server::GameHeadlessServer;

/// Console lines run against games with no window, renderer, audio, settings or endpoint (`console`): the server's
/// commands over `GameServer<()>`, each line once the game settled. A line prints after `> ` with its answer's lines on
/// the output, which carries answers alone, the log going where it always does. A line fails when its answer does, or
/// when a load it started or moved fails or does not settle, which ends the run; `quit` ends it too, and so does the
/// input's end, the game stopped in each case. A command only the windowed game's console runs answers that this run
/// has none. With the server's saves (`--saves`), `save`, `saves`, `saves delete` and `load` run on them, a save with
/// no thumbnail; with none they answer that the run keeps none.
pub(crate) struct GameRunConsole {
  /// The game's flow, with no view, so its loads settle as soon as they end.
  server: GameServer<()>,
  /// The server's commands, which `help` lists.
  registry: ConsoleRegistry<GameServerFamily>,
  /// Whole names of the commands the windowed game's console runs and this one does not, with each group none of whose
  /// commands this one runs (`camera`), in name order.
  windowed: Vec<String>,
  /// The process logger's levels, which `log level` shows and sets.
  log_levels: Arc<LogLevels>,
  /// Whether the run is a development one, running the development commands.
  is_development: bool,
  /// Lines answered while the game was paused whose command the loop has yet to take; a refusal goes to the log alone.
  followed: Vec<GameFollowedLine>,
}

impl GameRunConsole {
  /// Wait for a load a line started or moved to settle, apart from the answer's: an opening reads the whole tree, so
  /// it is given long past the few seconds one takes, and one past it fails its line rather than hang the run.
  const SETTLE_DEADLINE: Duration = Duration::from_secs(120);

  /// Longest wait between two looks at a line's answer: a reply from the loop wakes no one, and a paused loop
  /// publishes no frame.
  const POLL: Duration = Duration::from_millis(10);

  /// Runs the lines `plan` names, `log level` setting `log_levels`, as [`Self::run`] does.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found or the file of the lines cannot be opened, and as [`Self::run`] does.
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

  /// Creates the run of lines against `server`'s games, `log level` setting `log_levels`, development commands run when
  /// `is_development`.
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
    }
  }

  /// Runs the lines of `file`, else of standard input, answering on standard output, as [`Self::run`] does.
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

  /// Runs every line of `input` but blank ones, writing each with its answer to `output`, until `quit`, a line that
  /// fails or the input's end, then stops the game, joining its loop.
  ///
  /// # Errors
  ///
  /// Returns an error when the input cannot be read or the output written, or the server's (`GameServer::pump`): a
  /// loop that did not start or stopped stepping.
  pub(crate) fn run(mut self, input: impl BufRead, output: &mut impl Write) -> XrfResult<GameExit> {
    let ended: XrfResult<GameExit> = self.run_lines(input, output);

    self.server.stop();
    self.settle_followed();

    ended
  }

  /// Runs the lines of `input` as [`Self::run`] says, short of stopping the game.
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

  /// Runs line `text` with the game settled, as the line before it left it: applies the effects it asks, waits for its
  /// answer and writes both, then waits until the game settles again, writing why a load failed. Returns the run's end
  /// at `quit` or a failed line; `None` to go on.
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
        // The server's own, applied by it.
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

    writeln!(output, "> {text}")?;

    for line in &answer.lines {
      writeln!(output, "{line}")?;
    }

    output.flush()?;

    if !is_quit {
      self.settle(&mut failures)?;
    }

    self.settle_followed();

    for failure in &failures {
      writeln!(output, "{failure}")?;
    }

    output.flush()?;

    Ok(if answer.is_failed || !failures.is_empty() {
      Some(GameExit::new(
        GameExit::FAILURE_CODE,
        format!("the console line '{text}' failed"),
      ))
    } else if is_quit {
      Some(GameExit::new(GameExit::SUCCESS_CODE, "`quit` from the console's input"))
    } else {
      None
    })
  }

  /// Polls the lines followed, which log a refusal, forgetting those whose command was taken, refused or lost.
  fn settle_followed(&mut self) {
    let now: Instant = Instant::now();

    self.followed.retain_mut(|line| line.poll(now).is_pending());
  }

  /// Waits for `reply`, given up at the console's answer deadline, pumping the server meanwhile and keeping each load's
  /// failure in `failures`.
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

  /// Pumps the server until no load runs, keeping each load's failure in `failures`, and one that has not settled by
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

  /// Waits for the server's news a moment at most, then pumps it, keeping in `failures` why each load failed but a save
  /// put in place, whose line's answer says it.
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

  /// Returns the whole name of the command needing a window that line `text` names, or of its group: one the
  /// windowed game's console runs and this one does not; `None` for any line this console runs or does not know.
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

  /// Lists the whole names of the commands the windowed game's console runs (`GameRun::create_console`) and
  /// `registry` does not, with each group of theirs none of whose commands `registry` runs, in name order.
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
