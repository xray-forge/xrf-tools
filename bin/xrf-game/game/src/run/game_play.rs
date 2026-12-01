use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_platform::{Platform, PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_settings::{GameSettingsChanges, GameSettingsGroup};

use crate::console::commands::game_input_commands::GameInputCommands;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_layers::GameLayers;
use crate::run::game_cursor::GameCursor;
use crate::run::game_startup::GameStartup;
use crate::timing::game_main_lap::GameMainLap;
use crate::timing::game_main_part::GameMainPart;

/// The main thread from the window's opening to the game's end, as a chain of presentation layers over what they
/// share. Each frame it waits for the platform's events until a layer's next work is due or another thread wakes it
/// (the loop, the load, the control endpoint's reader, the renderer), offers each event down the
/// chain (what no layer keeps is the window's own: its close, its resize, the pause key), moves the flow on (a load's
/// view while it runs, then the game played), takes the console's answers that came, and moves every layer after it,
/// and has them draw, until the player, a console line or an agent quits, or the loop stops stepping. Each iteration's
/// work, the wait left out, and its parts are timed into the context's `GameMainTimes`.
pub(crate) struct GamePlay<'a> {
  /// What every layer acts on: the window, the view, the settings, the console, the flow.
  context: GameLayerContext<'a>,
  /// The layers, topmost first.
  layers: GameLayers<GameLayerContext<'a>>,
  /// How the hidden window first shows.
  startup: GameStartup,
  /// Whom the cursor was last handed to.
  cursor: GameCursor,
}

impl<'a> GamePlay<'a> {
  /// The key that pauses and resumes the game where no layer kept it: Escape, after the developer layer took it to
  /// shut the drawer or leave tools mode, and after the player's layer took it to end a free camera's flight. The
  /// Pause key is the developer layer's own (`DeveloperKeys::PAUSE`).
  const ESCAPE_PAUSE: PlatformScancode = PlatformScancode::ESCAPE;

  /// How often the main thread looks whether the hidden window may show: the frames it waits to see drawn wake nobody,
  /// as one comes many times a second for the whole run and only the first few matter.
  const HIDDEN_WAIT: Duration = Duration::from_millis(4);

  /// Play of `layers` over `context`, the window still hidden.
  pub(crate) fn new(context: GameLayerContext<'a>, layers: GameLayers<GameLayerContext<'a>>) -> Self {
    let cursor: GameCursor = GameCursor::of(layers.is_seized(), context.window_input.is_playing());

    Self {
      context,
      layers,
      startup: GameStartup::new(),
      cursor,
    }
  }

  /// What every layer acts on, as play leaves it.
  pub(crate) fn get_context_mut(&mut self) -> &mut GameLayerContext<'a> {
    &mut self.context
  }

  /// Plays until the player or an agent quits.
  ///
  /// # Errors
  ///
  /// Returns why the game being loaded did not open, or its loop did not start or stopped stepping.
  pub(crate) fn run(&mut self, platform: &mut Platform) -> XrfResult<()> {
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

        // Before the layers feed theirs, which play either way, so an agent's played input never takes the window
        // back.
        if self.context.window_input.filter(&mut events) {
          self
            .context
            .run_console(GameInputCommands::ON, GameConsoleAsker::Takeover);
        }

        self.layers.feed(platform.get_time(), &mut events);

        for event in &events {
          self.take_event(event);
        }
      }

      lap.end(GameMainPart::Events);

      if self.context.is_quitting() {
        return Ok(());
      }

      {
        xrf_profiler::scope!("main flow");
        self
          .context
          .flow
          .advance(self.context.view, self.context.settings.get())?;
      }

      lap.end(GameMainPart::Flow);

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

      if self.context.is_quitting() {
        return Ok(());
      }
    }
  }

  /// How long the wait for the platform's events may last: until the first layer's next work is due, however long
  /// that is, since what another thread brings (the loop's frames and events, the load's news, an agent's request, the
  /// level standing ready) ends the wait itself; and no longer than the hidden window's look while it is hidden.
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

  /// Applies what changed in the settings since the last frame, by group: the view draws with its groups' from this
  /// frame, the running game binds its keys again with the input group's and plays at the audio group's volumes; the
  /// window's wait for the next start. A game that starts later takes them as it starts.
  fn apply_settings(&mut self) {
    let changes: GameSettingsChanges = self.context.settings.take_changes();

    if changes.has_any(&[
      GameSettingsGroup::Render,
      GameSettingsGroup::View,
      GameSettingsGroup::Upscaling,
    ]) {
      self.context.view.apply_settings(self.context.settings.get());
    }

    if changes.has(GameSettingsGroup::Input)
      && let Some(running) = self.context.flow.get_running_mut()
    {
      running.rebind(&self.context.settings.get().input);
    }

    if changes.has(GameSettingsGroup::Audio)
      && let Some(running) = self.context.flow.get_running()
    {
      running.set_volumes(&self.context.settings.get().audio.volumes);
    }
  }

  /// Has the layers settle who holds the keyboard and the mouse after they moved on, at `at` on the platform's clock,
  /// as a console line switching a mode changes it with no event: every layer lets go of what it holds where a line
  /// turned the window's input off, since the releases of keys held then will never arrive; the cursor is handed over
  /// as it changes.
  fn settle_input(&mut self, at: Duration) {
    if self.context.window_input.take_release() {
      self.layers.release_input(at, &mut self.context);
    }

    self.layers.settle_input(at, &mut self.context);
    self.hand_cursor();
  }

  /// Hands the cursor to whom it is for now, where that changed: nobody while the window's input plays nothing, so it
  /// is free to leave or close the window by; else a layer holding the keyboard and the mouse, or the view.
  fn hand_cursor(&mut self) {
    let cursor: GameCursor = GameCursor::of(self.layers.is_seized(), self.context.window_input.is_playing());

    if cursor != self.cursor {
      self.cursor = cursor;
      cursor.hand(self.context.window);
    }
  }

  /// Takes one platform event: the window's own first (its close ends play, its resize fits the view), then down the
  /// chain, the cursor handed over as a layer seizes the keyboard and the mouse or gives them back; Escape, where no
  /// layer kept it and a game runs, switches the developer's pause as the console's `pause` does, a key's line.
  fn take_event(&mut self, event: &PlatformEvent) {
    match &event.kind {
      PlatformEventKind::Quit => return self.context.quit(),
      PlatformEventKind::Resized { .. } => return self.context.view.fit(self.context.window),
      _ => {}
    }

    let is_kept: bool = self.layers.take_event(event, &mut self.context);

    self.hand_cursor();

    if !is_kept && self.context.flow.get_running().is_some() && Self::is_escape_pause(&event.kind) {
      self
        .context
        .run_console(&GamePaceCommands::create_pause_line(None), GameConsoleAsker::Key);
    }
  }

  /// Whether `kind` presses Escape, its repeats aside, so a key held down switches the pause once.
  pub(crate) fn is_escape_pause(kind: &PlatformEventKind) -> bool {
    matches!(
      kind,
      PlatformEventKind::Key {
        scancode: Self::ESCAPE_PAUSE,
        is_down: true,
        is_repeat: false,
      }
    )
  }
}
