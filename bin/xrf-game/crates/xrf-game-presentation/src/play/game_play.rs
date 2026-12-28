use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_command::CommandDeclaration;
use xrf_game_platform::{Platform, PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_server::GameFlowStage;
use xrf_game_settings::{GameSettingsChanges, GameSettingsGroup};
use xrf_job::ThreadHeartbeat;

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_window_takeover::GameWindowTakeover;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_layers::GameLayers;
use crate::play::game_cursor::GameCursor;
use crate::play::game_quit_reason::GameQuitReason;
use crate::play::game_run_end::GameRunEnd;
use crate::play::game_startup::GameStartup;
use crate::play::timing::game_main_lap::GameMainLap;
use crate::play::timing::game_main_part::GameMainPart;

/// Main thread of the game, from the window's opening to the end of play, as a chain of layers over a shared context.
///
/// Each iteration waits for platform events, a layer's due time or a wake from another thread. It then offers events
/// down the layers, advances the flow and the console, and updates and draws the layers. Its work, without the wait, is
/// timed into `GameMainTimes`.
pub struct GamePlay<'a> {
  /// Context shared by the layers: window, view, settings, console and flow.
  context: GameLayerContext<'a>,
  /// Layers, topmost first.
  layers: GameLayers<GameLayerContext<'a>>,
  /// First show of the window, which opens hidden.
  startup: GameStartup<'a>,
  /// Current owner of the cursor.
  cursor: GameCursor,
}

impl<'a> GamePlay<'a> {
  /// Key that opens the menu when no layer uses it.
  ///
  /// The overlay takes Escape first to close the drawer, tools mode or the menu, and the player layer takes it to end a
  /// free camera flight.
  const ESCAPE_MENU: PlatformScancode = PlatformScancode::ESCAPE;

  /// Longest event wait while the window is hidden, since a drawn frame does not wake the thread.
  const HIDDEN_WAIT: Duration = Duration::from_millis(4);

  /// Creates play of `layers` over `context`; `startup` shows the window.
  pub fn new(
    context: GameLayerContext<'a>,
    layers: GameLayers<GameLayerContext<'a>>,
    startup: GameStartup<'a>,
  ) -> Self {
    let cursor: GameCursor = GameCursor::of(layers.is_seized(), context.window_input.is_playing());

    context.note_run_settings();

    Self {
      context,
      layers,
      startup,
      cursor,
    }
  }

  /// Returns the shared layer context.
  pub fn get_context_mut(&mut self) -> &mut GameLayerContext<'a> {
    &mut self.context
  }

  /// Plays until the player or an agent quits, or until a replay that must end the run reaches its end. Each iteration
  /// is a turn of the calling thread's `heartbeat`.
  ///
  /// # Errors
  ///
  /// Returns an error when the loading game did not open, or when its loop did not start or stopped stepping.
  pub fn run(&mut self, platform: &mut Platform, heartbeat: &ThreadHeartbeat) -> XrfResult<GameRunEnd> {
    let mut events: Vec<PlatformEvent> = Vec::new();
    // Always on, like the loop's tick times, at one clock read per boundary.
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
        // At rest there too while the system moves or resizes the window, which holds the thread on Windows.
        heartbeat.rest();
        platform.wait(wait, &mut events);
        heartbeat.beat();
        lap.end_wait();
      }

      {
        xrf_profiler::scope!("main events");

        // This runs before window input is filtered, so that input turned back on finds the window's real state.
        self.context.background.follow(&events);

        // This runs before the layers add their events, so an agent's input never triggers the takeover chord.
        if self.context.window_input.filter(&mut events)
          && let Some(line) = GameWindowTakeover::create_line()
        {
          self.context.run_console(&line, GameConsoleSource::Takeover);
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

        let advanced: XrfResult = self.context.advance_flow();

        // Noted before a failure ends play, so a crash report tells where it failed.
        self.context.note_run_state();
        advanced?;
      }

      lap.end(GameMainPart::Flow);

      if let Some(verdict) = self.context.flow.take_replayed() {
        return Ok(GameRunEnd::Replayed(verdict));
      }

      {
        xrf_profiler::scope!("main console");
        self.context.settle_console();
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
      self.context.main_times.record_iteration(&lap);

      lap.restart();

      if let Some(reason) = self.context.get_quitting() {
        return Ok(GameRunEnd::Quit(reason));
      }
    }
  }

  /// Returns the longest event wait: until the first layer is due, or the hidden window's poll interval.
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

  /// Applies the settings changed since the last frame to the view and the running game.
  ///
  /// Window settings apply at the next start.
  fn apply_settings(&mut self) {
    let changes: GameSettingsChanges = self.context.settings.take_changes();

    if !changes.is_empty() {
      self.context.note_run_settings();
    }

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

    if changes.has(GameSettingsGroup::Streaming)
      && let Some(running) = self.context.flow.get_running_mut()
    {
      running.set_streaming(&self.context.settings.get().streaming);
    }
  }

  /// Sets the running game's audio gains from the settings and the background state.
  fn set_audio(&self) {
    if let Some(running) = self.context.flow.get_running() {
      running.set_audio(&self.context.settings.get().audio, self.context.is_background());
    }
  }

  /// Passes a change of the background state to the renderer and the running game's mixer.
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

  /// Settles the owner of keyboard and mouse after the layers updated, since a console line can change it without an
  /// event.
  ///
  /// When window input was turned off, every layer releases its held input, whose key releases will never arrive. `at`
  /// is a time on the platform clock.
  fn settle_input(&mut self, at: Duration) {
    if self.context.window_input.take_release() {
      self.layers.release_input(at, &mut self.context);
    }

    self.layers.settle_input(at, &mut self.context);
    self.hand_cursor();
  }

  /// Passes the cursor to its current owner when that changed.
  fn hand_cursor(&mut self) {
    let cursor: GameCursor = GameCursor::of(self.layers.is_seized(), self.context.window_input.is_playing());

    if cursor != self.cursor {
      self.cursor = cursor;
      cursor.hand(self.context.window);
    }
  }

  /// Handles one platform event: closing ends play, resizing fits the view, and anything else goes down the layers.
  ///
  /// Escape no layer keeps opens the menu, but only over a game being played.
  fn take_event(&mut self, event: &PlatformEvent) {
    match &event.kind {
      PlatformEventKind::Quit => return self.context.quit(GameQuitReason::Window),
      PlatformEventKind::Resized { .. } => return self.context.view.fit(self.context.window),
      _ => {}
    }

    let is_kept: bool = self.layers.take_event(event, &mut self.context);

    self.hand_cursor();

    if !is_kept && self.context.server.get_stage() == GameFlowStage::Playing && Self::is_escape_menu(&event.kind) {
      match GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(true) }) {
        Ok(line) => {
          self.context.run_console(&line, GameConsoleSource::Key);
        }
        Err(refusal) => log::error!("Escape's line opening the menu is refused: {refusal}"),
      }
    }
  }

  /// Returns whether `kind` presses Escape, ignoring repeats.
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
