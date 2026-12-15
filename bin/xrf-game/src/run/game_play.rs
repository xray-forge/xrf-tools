use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_command::CommandDeclaration;
use xrf_game_platform::{Platform, PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_settings::{GameSettingsChanges, GameSettingsGroup};

use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};
use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_layers::GameLayers;
use crate::run::game_cursor::GameCursor;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_quit_reason::GameQuitReason;
use crate::run::game_run_end::GameRunEnd;
use crate::run::game_running::GameRunning;
use crate::run::game_startup::GameStartup;
use crate::tools::timing::game_main_lap::GameMainLap;
use crate::tools::timing::game_main_part::GameMainPart;
use crate::tools::timing::game_main_times::GameMainTimes;

/// Main thread from window open to game end, as a chain of presentation layers over shared context. Each frame it waits
/// for platform events until layer work is due or another thread wakes it, offers events down the chain, advances the
/// flow and console answers, then updates and draws layers until a quit or the loop stops. Each iteration's work,
/// excluding the wait, is timed into `GameMainTimes`.
pub(crate) struct GamePlay<'a> {
  /// Shared layer context: window, view, settings, console and flow.
  context: GameLayerContext<'a>,
  /// Layers, topmost first.
  layers: GameLayers<GameLayerContext<'a>>,
  /// First show of the hidden window.
  startup: GameStartup<'a>,
  /// Last cursor owner.
  cursor: GameCursor,
}

impl<'a> GamePlay<'a> {
  /// Menu key when no layer kept it: Escape, after the overlay uses it to close the drawer, leave tools mode or
  /// close the menu, and the player layer uses it to end a free camera flight. The Pause key belongs to the developer
  /// tools (`DevtoolsKeys::PAUSE`).
  const ESCAPE_MENU: PlatformScancode = PlatformScancode::ESCAPE;

  /// Poll interval for showing the hidden window, since drawn frames wake nobody and only the first few matter.
  const HIDDEN_WAIT: Duration = Duration::from_millis(4);

  /// Creates play of `layers` over `context`, `startup` showing the window still hidden.
  pub(crate) fn new(
    context: GameLayerContext<'a>,
    layers: GameLayers<GameLayerContext<'a>>,
    startup: GameStartup<'a>,
  ) -> Self {
    let cursor: GameCursor = GameCursor::of(layers.is_seized(), context.window_input.is_playing());

    Self {
      context,
      layers,
      startup,
      cursor,
    }
  }

  /// Returns the shared layer context.
  pub(crate) fn get_context_mut(&mut self) -> &mut GameLayerContext<'a> {
    &mut self.context
  }

  /// Plays until the player or an agent quits, or a replay asked to end the run at its end reaches it.
  ///
  /// # Errors
  ///
  /// Returns an error when the loading game did not open, or its loop did not start or stopped stepping.
  pub(crate) fn run(&mut self, platform: &mut Platform) -> XrfResult<GameRunEnd> {
    let mut events: Vec<PlatformEvent> = Vec::new();
    // Always on, as the loop's tick times are: a clock read at each boundary between the iteration's stretches.
    let mut lap: GameMainLap = GameMainLap::begin(Instant::now());

    loop {
      xrf_profiler::scope!("main iteration");

      self.apply_settings();
      self
        .startup
        .show_when_covered(self.context.window, self.context.view, self.cursor);
      events.clear();

      {
        xrf_profiler::scope!("main wait");
        let wait: Duration = self.get_wait();

        lap.pass();
        platform.wait(wait, &mut events);
        lap.end_wait();
      }

      {
        xrf_profiler::scope!("main events");

        // Before window input drops focus while off, so input taken back finds the window as it stands.
        self.context.background.follow(&events);

        // Before the layers feed theirs, which play either way, so an agent's played input never takes the window
        // back.
        if self.context.window_input.filter(&mut events) {
          match GameWindowInputCommand::create_line(&GameWindowInputArguments { switch: Some(true) }) {
            Ok(line) => {
              self.context.run_console(&line, GameConsoleSource::Takeover);
            }
            Err(refusal) => log::error!("The takeover chord's line is refused: {refusal}"),
          }
        }

        self.layers.feed(platform.get_time(), &mut events);

        for event in &events {
          self.take_event(event);
        }

        self.settle_background();
      }

      lap.end(GameMainPart::Events);

      if let Some(reason) = self.context.get_quitting() {
        return Ok(GameRunEnd::Quit(reason));
      }

      {
        xrf_profiler::scope!("main flow");
        let is_background: bool = self.is_background();

        self
          .context
          .flow
          .advance(self.context.view, self.context.settings.get(), is_background)?;
      }

      lap.end(GameMainPart::Flow);

      if let Some(verdict) = self.context.flow.get_running().and_then(GameRunning::find_ended_replay) {
        return Ok(GameRunEnd::Replayed(verdict));
      }

      {
        xrf_profiler::scope!("main console");
        self.context.settle_console();
        self.context.settle_saves();
      }

      lap.end(GameMainPart::Console);

      {
        xrf_profiler::scope!("main layers update");
        self.layers.update(&mut self.context)?;
      }

      lap.end(GameMainPart::LayersUpdate);
      self.settle_input(platform.get_time());
      lap.pass();

      {
        xrf_profiler::scope!("main draw");
        self.layers.draw(&mut self.context);
      }

      lap.end(GameMainPart::Draw);
      if let Some(main_times) = self.context.extensions.get_mut::<GameMainTimes>() {
        main_times.record_iteration(&lap);
      }

      lap.restart();

      if let Some(reason) = self.context.get_quitting() {
        return Ok(GameRunEnd::Quit(reason));
      }
    }
  }

  /// Returns the event wait: until the first layer's next work is due, since other threads end the wait themselves, and
  /// no longer than the hidden window poll while hidden.
  fn get_wait(&self) -> Duration {
    let due: Duration = self
      .layers
      .get_due()
      .map_or(Duration::MAX, |due| due.saturating_duration_since(Instant::now()));

    if self.startup.is_shown() {
      due
    } else {
      due.min(Self::HIDDEN_WAIT)
    }
  }

  /// Applies settings changed since the last frame by group: the view draws with them from this frame, the running game
  /// rebinds keys and sets audio gains, and window settings wait for the next start. A game started later takes them
  /// at start.
  fn apply_settings(&mut self) {
    let changes: GameSettingsChanges = self.context.settings.take_changes();

    if changes.has_any(&[
      GameSettingsGroup::Render,
      GameSettingsGroup::View,
      GameSettingsGroup::Upscaling,
      GameSettingsGroup::World,
    ]) {
      self.context.view.apply_settings(self.context.settings.get());
    }

    if changes.has(GameSettingsGroup::Input)
      && let Some(running) = self.context.flow.get_running_mut()
    {
      running.rebind(&self.context.settings.get().input);
    }

    if changes.has(GameSettingsGroup::Audio) {
      self.set_audio();
    }
  }

  /// Returns whether the game is in the background, window input as it stands.
  fn is_background(&self) -> bool {
    self.context.background.is_background(&self.context.window_input)
  }

  /// Sets the running game's audio gains from the settings, as the background is heard while in it.
  fn set_audio(&self) {
    if let Some(running) = self.context.flow.get_running() {
      running.set_audio(&self.context.settings.get().audio, self.is_background());
    }
  }

  /// Tells the renderer and the running game's mixer when the game goes into the background or comes back, its window's
  /// focus or window input having changed; a console line switching window input is taken at the next frame's.
  fn settle_background(&mut self) {
    let Some(is_background) = self.context.background.take_change(&self.context.window_input) else {
      return;
    };

    log::debug!(
      "The game is in the {}",
      if is_background { "background" } else { "foreground" }
    );
    self.context.view.set_background(is_background);
    self.set_audio();
  }

  /// Settles keyboard and mouse ownership after layers updated, at `at` on the platform clock, since a console line can
  /// switch modes without an event. When window input was turned off, every layer releases held input, as those key
  /// releases will never arrive; the cursor is handed over on change.
  fn settle_input(&mut self, at: Duration) {
    if self.context.window_input.take_release() {
      self.layers.release_input(at, &mut self.context);
    }

    self.layers.settle_input(at, &mut self.context);
    self.hand_cursor();
  }

  /// Hands the cursor to its current owner on change: nobody while window input plays nothing, else a layer holding
  /// input, or the view.
  fn hand_cursor(&mut self) {
    let cursor: GameCursor = GameCursor::of(self.layers.is_seized(), self.context.window_input.is_playing());

    if cursor != self.cursor {
      self.cursor = cursor;
      cursor.hand(self.context.window);
    }
  }

  /// Takes one platform event: window events first (close ends play, resize fits the view), then down the chain,
  /// handing the cursor as layers seize or release input. Escape not kept by a layer opens the menu over a game played;
  /// it does nothing while a game loads or none runs.
  fn take_event(&mut self, event: &PlatformEvent) {
    match &event.kind {
      PlatformEventKind::Quit => return self.context.quit(GameQuitReason::Window),
      PlatformEventKind::Resized { .. } => return self.context.view.fit(self.context.window),
      _ => {}
    }

    let is_kept: bool = self.layers.take_event(event, &mut self.context);

    self.hand_cursor();

    if !is_kept && self.context.flow.get_stage() == GameFlowStage::Playing && Self::is_escape_menu(&event.kind) {
      match GameMenuCommand::create_line(&GameMenuArguments { switch: Some(true) }) {
        Ok(line) => {
          self.context.run_console(&line, GameConsoleSource::Key);
        }
        Err(refusal) => log::error!("Escape's line opening the menu is refused: {refusal}"),
      }
    }
  }

  /// Returns whether `kind` presses Escape, ignoring repeats, so a held key opens the menu once.
  pub(crate) fn is_escape_menu(kind: &PlatformEventKind) -> bool {
    matches!(
      kind,
      PlatformEventKind::Key {
        scancode: Self::ESCAPE_MENU,
        is_down: true,
        is_repeat: false,
      }
    )
  }
}
