use std::sync::mpsc::Receiver;
use std::time::Instant;

use xrf_error::XrfResult;
#[cfg(feature = "mcp")]
use xrf_game_console::ConsoleAnswer;
use xrf_game_console::{ConsoleCompletion, ConsoleReply};
use xrf_game_platform::PlatformWindow;
use xrf_game_settings::GameSettingsStore;
use xrf_renderer::RenderCapture;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::console::game_console::GameConsole;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::lent::game_console_play::GameConsolePlay;
use crate::developer::game_panels::GamePanels;
use crate::input::game_window_input::GameWindowInput;
use crate::memory::game_memory_watch::GameMemoryWatch;
use crate::read::standing::game_standing::GameStanding;
use crate::render::game_view::GameView;
use crate::run::game_flow::GameFlow;
use crate::run::game_running::GameRunning;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::state::game_command::GameCommand;
use crate::timing::game_main_times::GameMainTimes;

/// What every presentation layer acts on beside its own state: the window and the view drawn in it, the run's settings,
/// the flow (the load running, the game played, the player's look), the developer panels held open, whether the
/// window's own input plays, the process's memory as last read, what the main thread's work costs, the writer every
/// screenshot is saved by, and the console every layer runs its lines through.
/// Play owns it and lends it to each layer in turn, so no layer holds another.
pub(crate) struct GameLayerContext<'a> {
  pub window: &'a mut PlatformWindow,
  pub view: &'a GameView,
  /// The settings the run plays with: lent to the console for each line, what changed applied by play once a frame.
  pub settings: GameSettingsStore,
  /// The load running and the game played.
  pub flow: GameFlow,
  /// The developer layer's panels held open: lent to the console for each line, drawn by the developer layer.
  pub panels: GamePanels,
  /// Whether the window's own input plays: lent to the console for each line, read by play where it takes the
  /// window's events, shown by the developer layer while off.
  pub window_input: GameWindowInput,
  /// The process's memory: read by the developer layer at most once a second as it builds, lent to the panels and the
  /// control's reads as last read.
  pub memory: GameMemoryWatch,
  /// What the main thread's iterations and the developer layer's builds cost: recorded by play and by the developer
  /// layer as they run, lent to the console for each line, read by the readout, the panels and the control's reads.
  pub main_times: GameMainTimes,
  /// The thread every screenshot is written on, the console's and the bridge's alike, ended with play.
  screenshots: GameScreenshotWriter,
  console: GameConsole,
  /// The lines run through the console, kept until each is answered and shown in the order they were entered.
  console_flights: GameConsoleFlights,
  /// Whether a layer asked the game to quit.
  is_quitting: bool,
}

impl<'a> GameLayerContext<'a> {
  /// The context of a run in `window`, drawn in `view`, playing with `settings`, its game the one `flow` loads, the
  /// window's own input as `window_input` starts it, its lines run through `console`, its screenshots written by
  /// `screenshots`.
  pub(crate) fn new(
    window: &'a mut PlatformWindow,
    view: &'a GameView,
    settings: GameSettingsStore,
    flow: GameFlow,
    window_input: GameWindowInput,
    console: GameConsole,
    screenshots: GameScreenshotWriter,
  ) -> Self {
    Self {
      window,
      view,
      settings,
      flow,
      panels: GamePanels::default(),
      window_input,
      memory: GameMemoryWatch::default(),
      main_times: GameMainTimes::default(),
      screenshots,
      console,
      console_flights: GameConsoleFlights::default(),
      is_quitting: false,
    }
  }

  /// Runs the console line `text`, which `asker` entered, the drawer or an agent, against the settings and the running
  /// game: kept until it is answered, at once or once the loop read what it asked, and shown in the order lines were
  /// entered; what it asks of play applied. An agent takes its answer by the ticket (`take_console_answer`).
  pub(crate) fn run_console(&mut self, text: &str, asker: GameConsoleAsker) -> GameConsoleTicket {
    let view: &GameView = self.view;
    let reply: ConsoleReply = self.console.execute(
      GameConsolePlay {
        settings: &mut self.settings,
        panels: &mut self.panels,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
      },
      self.flow.get_running_mut().map(|running| running.lend_console(view)),
      text,
    );

    for effect in self.console.take_effects() {
      match effect {
        GameConsoleEffect::Quit => self.is_quitting = true,
        GameConsoleEffect::Screenshot(ask) => self.take_screenshot(ask),
      }
    }

    self.console_flights.begin(text, reply, asker, Instant::now())
  }

  /// Takes the screenshot `ask` asks of the view as it stands now, answered on its reply once the writer saved it, or
  /// at once with why not: the renderer is asked for the frame (`GameView::screenshot` for a clean one, the presented
  /// frame for one with the tools), what it shows is read, and both are handed to the writer, so the main thread never
  /// waits for the frame or the file. Nothing is sent to the loop.
  pub(crate) fn take_screenshot(&self, ask: GameScreenshotAsk) {
    let GameScreenshotAsk { kind, place, reply } = ask;

    // Refused before the renderer is asked, so a burst past the writer's room draws nothing more.
    if let Some(reason) = self.screenshots.check_room() {
      return GameScreenshotWriter::refuse(&reply, reason);
    }

    let asked: Instant = Instant::now();
    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(
      &GameStanding::read(self, asked),
      self.view.get_frame_report().as_deref(),
      kind,
    );
    let frame: Receiver<XrfResult<RenderCapture>> = if kind.is_tools() {
      self.view.capture()
    } else {
      self.view.screenshot()
    };

    self.screenshots.write(GameScreenshotJob {
      frame,
      name: GameScreenshotName {
        place,
        time: GameScreenshotTime::read_local(),
        level: metadata.level.clone(),
      },
      metadata,
      asked,
      reply,
    });
  }

  /// Polls the console lines still awaiting their answers: an agent's handed over as it comes, the drawer's readied in
  /// order, one past its deadline answered that none came. Play calls it once a frame, before the layers update.
  pub(crate) fn settle_console(&mut self) {
    self.console_flights.settle(Instant::now());
  }

  /// The answer of the agent's console line `ticket`, once it came; none before.
  #[cfg(feature = "mcp")]
  pub(crate) fn take_console_answer(&mut self, ticket: GameConsoleTicket) -> Option<ConsoleAnswer> {
    self.console_flights.take_answer(ticket)
  }

  /// Forgets the agent's console line `ticket`, whose answer nobody will take (`GameConsoleFlights::forget_answer`).
  #[cfg(feature = "mcp")]
  pub(crate) fn forget_console_answer(&mut self, ticket: GameConsoleTicket) {
    self.console_flights.forget_answer(ticket);
  }

  /// What the console line `text` may become, as Tab completes it: the line completed, and its choices with their
  /// hints.
  pub(crate) fn complete_console(&mut self, text: &str) -> ConsoleCompletion {
    self.console.complete(
      GameConsolePlay {
        settings: &mut self.settings,
        panels: &mut self.panels,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
      },
      text,
    )
  }

  /// The console lines answered since the last take, each with its answer, in the order entered.
  pub(crate) fn take_console_lines(&mut self) -> Vec<GameConsoleShown> {
    self.console_flights.take_shown()
  }

  /// Sends the player's own command to the game's loop, answering the latest frame's tick read once the loop took it
  /// into its channel, which bounds the tick that takes it; none where it was not taken. A refusal goes unsaid: the
  /// player sends many a second, a replay refuses them all until its end while the look follows the replay instead,
  /// and a stopped loop ends play at the player's layer's next check (`GameRunning::check`). None is sent while the
  /// game opens.
  pub(crate) fn send_player(&self, command: GameCommand) -> Option<u64> {
    let running: &GameRunning = self.flow.get_running()?;

    // Refused only as above, each case shown elsewhere; nothing more to tell.
    running.send(command).ok()?;

    Some(running.get_latest().map_or(0, |frame| frame.tick))
  }

  /// Ends play once the frame is done.
  pub(crate) fn quit(&mut self) {
    self.is_quitting = true;
  }

  pub(crate) fn is_quitting(&self) -> bool {
    self.is_quitting
  }
}
