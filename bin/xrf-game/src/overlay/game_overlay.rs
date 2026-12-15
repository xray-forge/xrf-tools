use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

use log::Level;
use xrf_error::XrfResult;
use xrf_game_console::{ConsoleChoice, ConsoleCompletion};
use xrf_game_devtools::{
  DevtoolsEntry, DevtoolsEntryKind, DevtoolsPanelKind, DevtoolsProcessMemory, DevtoolsReadout, DevtoolsSuggestion,
};
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopModel;
use xrf_game_overlay::{OverlayBuild, OverlayFrame, OverlayHold, OverlayHolds, OverlayToast, OverlayView};
use xrf_game_platform::{PlatformEvent, PlatformSize, PlatformWindow};
use xrf_game_state::{
  GameConditionModel, GameControl, GameFrame, GameInventoryModel, GameSearchModel, GameWeaponModel,
};
use xrf_game_ui::{UiHud, UiInventory, UiMainMenu, UiSaves, UiSearch};
use xrf_logging::{LogEntry, LogTail, LogTaken};
use xrf_world::WorldHostCamera;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_save_commands::GameSaveCommands;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::hud::game_hud::GameHud;
use crate::hud::game_hud_frame::GameHudFrame;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::overlay::game_overlay_build::GameOverlayBuild;
use crate::overlay::game_overlay_host::GameOverlayHost;
use crate::overlay::game_overlay_taken::GameOverlayTaken;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_running::GameRunning;
use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::screen::game_screen::GameScreen;
use crate::screen::game_search_window::GameSearchWindow;
use crate::tools::devtools::game_menu_bar::GameMenuBar;
use crate::tools::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::tools::devtools::game_panel_commands::GamePanelCommands;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_sources::GamePanelSources;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::devtools::game_readout_lines::GameReadoutLines;
use crate::tools::draw::game_draw_context::GameDrawContext;
use crate::tools::draw::game_drawing::GameDrawing;
use crate::tools::memory::game_memory_watch::GameMemoryWatch;
use crate::tools::memory::game_process_memory::GameProcessMemory;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::screenshot::game_screenshot_commands::GameScreenshotCommands;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::tools::timing::game_render_commands::GameRenderCommands;
use crate::tools::timing::game_tick_times::GameTickTimes;
use crate::view::game_view_target::GameViewTarget;

/// The overlay as the game runs it, above every other layer: the one egui host (`GameOverlayHost`) showing the menu
/// bar, the console drawer, toasts, readouts, open panels, tool drawings, the window input notice, the paused banner,
/// the loading view, the main menu, the player's HUD (`GameHud`) and screens. It takes keyboard and mouse while
/// anything holds them: the drawer, tools mode (`GamePanels`), the player's screen (`GameRunning::get_screen`) or the
/// main menu (`GameFlow::is_menu_open`), each read from its owner when asked. It builds about 30 times a second, sooner
/// after input, timing each build into `GameMainTimes`.
pub(crate) struct GameOverlay {
  host: GameOverlayHost,
  /// What held input when last read, to tell the layers below when it seizes or lets go.
  held: OverlayHolds,
  /// Log records the console shows.
  log: Arc<LogTail>,
  /// Last send time; `None` before the first.
  sent: Option<Instant>,
  /// Whether input arrived since the last send.
  is_changed: bool,
  /// Panel sources, owning their views.
  sources: GamePanelSources,
  /// Menu bar source, owning the menu bar.
  menu_bar: GameMenuBar,
  /// Main menu source, owning the main menu.
  main_menu: GameMainMenu,
  /// Tool drawings, sent from each build.
  drawing: GameDrawing,
  /// Item pictures leased for the panels and the player's screens.
  item_icons: GameItemIcons,
}

impl GameOverlay {
  /// Build period, about 30 times a second.
  const PERIOD: Duration = Duration::from_millis(33);

  /// Target of the dropped-records warning.
  const DROPPED_TARGET: &'static str = "xrf_logging";

  /// Build period after input, about a 120 Hz frame, so keys answer at once without building per mouse event.
  const INPUT_PERIOD: Duration = Duration::from_millis(8);

  /// Creates the layer with the console closed, showing `log`.
  pub(crate) fn new(log: Arc<LogTail>) -> Self {
    Self {
      host: GameOverlayHost::default(),
      held: OverlayHolds::default(),
      log,
      sent: None,
      is_changed: false,
      sources: GamePanelSources::default(),
      menu_bar: GameMenuBar::default(),
      main_menu: GameMainMenu::default(),
      drawing: GameDrawing::default(),
      item_icons: GameItemIcons::default(),
    }
  }

  /// Lists `suggestions` under the console's field.
  fn suggest(&mut self, suggestions: Vec<DevtoolsSuggestion>) {
    self.host.get_devtools_mut().get_console_mut().suggest(suggestions);
    self.is_changed = true;
  }

  /// Replaces the line being typed with `line`, as completed.
  fn complete(&mut self, line: String) {
    self.host.get_devtools_mut().get_console_mut().complete(line);
    self.is_changed = true;
  }

  /// Adds `entries` at the bottom of the console, shown at the next build.
  fn push_entries(&mut self, entries: impl IntoIterator<Item = DevtoolsEntry>) {
    let console = self.host.get_devtools_mut().get_console_mut();

    for entry in entries {
      console.push(entry);
      self.is_changed = true;
    }
  }

  /// Creates drawer entries for an answered line: the echo, tagged with who ran it, then each answer line.
  fn create_line_entries(shown: GameConsoleShown) -> impl Iterator<Item = DevtoolsEntry> {
    let GameConsoleShown { text, source, answer } = shown;
    let kind: DevtoolsEntryKind = if answer.is_failed {
      DevtoolsEntryKind::Failure
    } else {
      DevtoolsEntryKind::Answer
    };

    std::iter::once(DevtoolsEntry {
      kind: DevtoolsEntryKind::Echo {
        by: source.get_tag().map(str::to_owned),
      },
      text,
    })
    .chain(answer.lines.into_iter().map(move |text| DevtoolsEntry {
      kind: kind.clone(),
      text,
    }))
  }

  /// Creates drawer entries for taken log records, preceded by a dropped-count warning when any were dropped.
  fn create_log_entries(taken: LogTaken) -> impl Iterator<Item = DevtoolsEntry> {
    let LogTaken { entries, dropped } = taken;
    let dropped: Option<DevtoolsEntry> = (dropped > 0).then(|| DevtoolsEntry {
      kind: DevtoolsEntryKind::Log {
        level: Level::Warn,
        target: String::from(Self::DROPPED_TARGET),
      },
      text: format!(
        "{dropped} log records came faster than the console takes them and were let go; the log file holds every one"
      ),
    });

    dropped.into_iter().chain(
      entries
        .into_iter()
        .map(|LogEntry { level, target, message }| DevtoolsEntry {
          kind: DevtoolsEntryKind::Log { level, target },
          text: message,
        }),
    )
  }

  /// Returns the screenshot `event` asks for by the game's bindings, or `None` when bound otherwise or the drawer is
  /// open, as in X-Ray. Tools mode takes a shot with tools, else a clean one; handled here, above every layer, so it
  /// works in tools mode, paused, flying and replaying.
  fn find_screenshot(
    event: &PlatformEvent,
    context: &GameLayerContext<'_>,
    is_drawer_open: bool,
  ) -> Option<GameScreenshotKind> {
    let press: GameBindingPress = context.flow.get_running()?.read_input(event)?;

    GameScreenshotKind::of_key(press, is_drawer_open, Self::is_tools(context))
  }

  /// Returns the line the quick save or quick load key runs, `None` for another key, while the drawer has the keyboard
  /// or while the menu is open, as X-Ray takes neither from its menu.
  fn find_quick_line(
    event: &PlatformEvent,
    context: &GameLayerContext<'_>,
    is_drawer_open: bool,
  ) -> Option<&'static str> {
    if is_drawer_open || context.flow.is_menu_open() {
      return None;
    }

    match context.flow.get_running()?.read_input(event)? {
      GameBindingPress::QuickSave => Some(GameSaveCommands::SAVE),
      GameBindingPress::QuickLoad => Some(GameSaveCommands::LOAD),
      _ => None,
    }
  }

  /// Returns whether tools mode is on, as the open panels hold it; off in a game assembled without them.
  fn is_tools(context: &GameLayerContext<'_>) -> bool {
    context.extensions.get::<GamePanels>().is_some_and(GamePanels::is_tools)
  }

  /// Reads what holds input from each owner: the drawer here, tools mode from the panels, the screen from the game
  /// running and the main menu from the flow.
  fn read_holds(&self, context: &GameLayerContext<'_>) -> OverlayHolds {
    self.host.hold(OverlayHolds {
      is_drawer: false,
      is_tools: Self::is_tools(context),
      is_screen: context
        .flow
        .get_running()
        .is_some_and(|running| running.get_screen().is_some()),
      is_menu: context.flow.is_menu_open(),
    })
  }

  /// Reads what holds input now and returns the reply to the change from what held it when last read: seized or let
  /// go, else handled.
  fn settle_holds(&mut self, context: &GameLayerContext<'_>) -> GameInputReply {
    let was: bool = self.held.is_any();

    self.held = self.read_holds(context);

    match (was, self.held.is_any()) {
      (false, true) => GameInputReply::Captured,
      (true, false) => GameInputReply::Released,
      _ => GameInputReply::Handled,
    }
  }

  /// Returns the delay until the next build.
  fn get_period(&self) -> Duration {
    if self.is_changed {
      Self::INPUT_PERIOD
    } else {
      Self::PERIOD
    }
  }

  /// The tangent of half the world lens's horizontal view in `window`: its vertical view widened by the window's aspect.
  fn get_half_width_tangent(window: &PlatformWindow) -> f32 {
    let PlatformSize { width, height } = window.get_size();
    let aspect: f32 = if height == 0 { 1.0 } else { width as f32 / height as f32 };

    (WorldHostCamera::default().field_of_view.to_radians() / 2.0).tan() * aspect
  }

  /// Closes the player's screen open over the game, letting input go back to the game.
  fn close_screen(&mut self, context: &mut GameLayerContext<'_>) {
    if let Some(running) = context.flow.get_running_mut() {
      running.set_screen(None);
    }

    self.is_changed = true;
  }

  /// Returns the commands `ask` asks of the player as its window showed the player's `inventory` and the holder
  /// `searched`: the inventory's, or a search window's against the holder it showed; none for closing, which is the
  /// window's, and none for a window whose model it no longer has.
  fn read_window_ask(
    ask: GamePlayerAsk,
    inventory: Option<&GameInventoryModel>,
    searched: Option<&GameSearchModel>,
  ) -> Vec<InventoryCommand> {
    match ask {
      _ if ask.is_close() => Vec::new(),
      GamePlayerAsk::Inventory(action) => inventory
        .and_then(|inventory| GameInventoryWindow::read(action, inventory))
        .into_iter()
        .collect(),
      GamePlayerAsk::Search(action) => searched
        .map(|searched| GameSearchWindow::read(action, searched))
        .unwrap_or_default(),
    }
  }

  /// Reads the overlay view of `window`.
  fn read_view(window: &PlatformWindow) -> OverlayView {
    let PlatformSize { width, height } = window.get_size();

    OverlayView {
      width,
      height,
      scale: window.get_scale(),
      pixel_density: window.get_pixel_density(),
    }
  }
}

impl GameLayer<GameLayerContext<'_>> for GameOverlay {
  /// Handles `event`: the screenshot key while the drawer is shut, the console, tools and pause keys always, and all
  /// input while anything holds it, seizing or releasing input as holds open or close. Screenshot, tools, Escape and
  /// pause keys run `screenshot`, `tools`, `menu off` and `pause` lines, so each has one home; Escape closes the hold in
  /// front.
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputReply {
    if let Some(kind) = Self::find_screenshot(event, context, self.host.is_drawer_open()) {
      context.run_console(
        &GameScreenshotCommands::create_line(kind),
        GameConsoleSource::Screenshot,
      );

      return GameInputReply::Handled;
    }

    if let Some(line) = Self::find_quick_line(event, context, self.host.is_drawer_open()) {
      context.run_console(line, GameConsoleSource::Save);

      return GameInputReply::Handled;
    }

    let holds: OverlayHolds = self.read_holds(context);

    // The inventory key closes the screen it opened while keys reach it, read by the player's bindings as the player
    // layer read it; typed into the drawer over it, it is the drawer's.
    if holds.get_front() == Some(OverlayHold::Screen)
      && context.flow.get_running().and_then(|running| running.read_input(event)) == Some(GameBindingPress::Inventory)
    {
      self.close_screen(context);

      return self.settle_holds(context);
    }

    let taken: GameOverlayTaken = self.host.take(event, Self::read_view(context.window), holds);

    if taken == GameOverlayTaken::Passed {
      return GameInputReply::Unhandled;
    }

    // The drawer turns only on an event the overlay took; the context mirrors it for whoever reads where the game
    // stands.
    if let Some(panels) = context.extensions.get_mut::<GamePanels>() {
      panels.set_drawer_open(self.host.is_drawer_open());
    }

    self.is_changed = true;

    // The clipboard is read only for a paste, here on the main thread, as SDL keeps it.
    if self.host.take_paste_asked()
      && let Some(text) = context.window.get_clipboard_mut().read()
    {
      self.host.paste(text);
    }

    match taken {
      GameOverlayTaken::ToolsAsked => {
        context.run_console(
          &GamePanelCommands::create_tools_line(!Self::is_tools(context)),
          GameConsoleSource::Key,
        );
      }
      GameOverlayTaken::CloseAsked(OverlayHold::Tools) => {
        context.run_console(&GamePanelCommands::create_tools_line(false), GameConsoleSource::Key);
      }
      // Only where a game runs: there is nothing to pause before.
      GameOverlayTaken::PauseAsked if context.flow.get_running().is_some() => {
        context.run_console(&GamePaceCommands::create_pause_line(None), GameConsoleSource::Key);
      }
      GameOverlayTaken::CloseAsked(OverlayHold::Screen) => self.close_screen(context),
      // Only over a game played: with none the menu is all there is.
      GameOverlayTaken::CloseAsked(OverlayHold::Menu) if context.flow.get_stage() == GameFlowStage::Playing => {
        context.run_console(
          &GamePlayCommands::create_menu_line(Some(GameConsoleSwitch::Off)),
          GameConsoleSource::Key,
        );
      }
      _ => {}
    }

    self.settle_holds(context)
  }

  /// Follows tools mode, the main menu and the player's screen changed by a console line, a key the player layer read
  /// or the flow, seizing or releasing input. The menu covers the player's screens, so opening it closes the one open;
  /// a search window closes once its holder's model is refused, out of reach (X-Ray's `CUIActorMenu::CheckDistance`)
  /// or by the search rule.
  fn settle_input(&mut self, context: &mut GameLayerContext<'_>) -> GameInputReply {
    let is_menu: bool = context.flow.is_menu_open();

    if let Some(running) = context.flow.get_running_mut() {
      let is_gone: bool = running.is_screen_gone();

      if is_menu || is_gone {
        running.set_screen(None);
      }
    }

    if self.read_holds(context) == self.held {
      return GameInputReply::Unhandled;
    }

    self.is_changed = true;

    match self.settle_holds(context) {
      GameInputReply::Handled => GameInputReply::Unhandled,
      reply => reply,
    }
  }

  /// Runs drawer lines, completes and suggests the typed line, and takes the loading picture.
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    // The drawer shows each line's answer as the context readies it, in the order entered.
    for line in self.host.get_devtools_mut().get_console_mut().take_entered() {
      context.run_console(&line, GameConsoleSource::Drawer);
    }

    if let Some(line) = self.host.get_devtools_mut().get_console_mut().take_completing() {
      self.complete(context.complete_console(&line).line);
    }

    // After a completion, so the line it left is suggested from at once.
    if let Some(line) = self.host.get_devtools_mut().get_console_mut().take_typed() {
      let ConsoleCompletion { choices, .. } = context.complete_console(&line);

      self.suggest(
        choices
          .into_iter()
          .map(|ConsoleChoice { name, hint, line }| DevtoolsSuggestion { text: name, hint, line })
          .collect(),
      );
    }

    if let Some(picture) = context.flow.take_loading_picture() {
      self.host.set_loading_picture(&picture);
    }

    Ok(())
  }

  /// Shows lines run and new log records, then builds and draws the layer when its period passed or after input:
  /// readouts in the corners, or the loading view while the level loads.
  fn draw(&mut self, context: &mut GameLayerContext<'_>) {
    // The tail keeps info and up whatever the filter shows, so a filter raised and lowered again loses nothing, and
    // debug records only while the filter is lowered to them.
    self.log.set_level(
      self
        .host
        .get_devtools_mut()
        .get_console()
        .get_log()
        .get_filter()
        .get_kept_level(),
    );
    let shown: Vec<GameConsoleShown> = context.take_console_lines();

    // The last tools' line answered shows as a toast, which the host keeps only while the drawer is shut.
    if let Some(toast) = shown.iter().rev().find_map(|shown| shown.create_toast(Instant::now())) {
      self.host.toast(toast);
      self.is_changed = true;
    }

    // A game that did not open leaves the menu, telling why.
    if let Some(failure) = context.flow.take_failure() {
      self.host.toast(OverlayToast {
        line: failure,
        is_failed: true,
        at: Instant::now(),
      });
      self.is_changed = true;
    }

    self.push_entries(shown.into_iter().flat_map(Self::create_line_entries));
    self.push_entries(Self::create_log_entries(self.log.take()));

    let now: Instant = Instant::now();
    let period: Duration = self.get_period();

    if self.sent.is_some_and(|sent| now.duration_since(sent) < period) {
      return;
    }

    xrf_profiler::scope!("overlay draw");

    self.sent = Some(now);
    self.is_changed = false;

    // The process's memory, read at most once a second whatever the build's rate, for the readout and the panels.
    if let Some(memory) = context.extensions.get_mut::<GameMemoryWatch>() {
      memory.read_if_due(now, GameProcessMemory::read);
    }

    // Where the game stands, read once a build: the readout, the menu bar, the panels' simulation state and what the
    // tools draw are all shown from it, as the status read and a capture's metadata render it.
    let status: GamePresentationStatus = GamePresentationStatus::read(context, now);
    // Each panel the game holds open is filled from what the build lends, the view's latest frame report among it,
    // which the readout shows too. A click on the view the last build saw is lent once, to a panel that picks while
    // open, else let go.
    let open: &BTreeSet<DevtoolsPanelKind> = &status.tools.panels;
    let host: Option<&Arc<GamePresentationHost>> = context.flow.get_host();

    // Item pictures the last build drew, asked of the worker or leased as decoded, for the panels and screens alike.
    self.item_icons.update(
      host.map(|host| host.get_items()),
      || host.and_then(|host| host.get_host().get_file_system().search().ok()),
      self.host.get_images(),
    );

    let panel_context: GamePanelContext<'_> = GamePanelContext {
      click: self.host.take_view_click(),
      pace: status.get_sim_state().cloned(),
      item_icons: Some(&self.item_icons),
      ..GamePanelContext::of(context, now)
    };
    // The 1% low over the span the `frame_times` line reads, so the two agree; copied under the render thread's lock and
    // sorted after it is let go.
    let times: Vec<f32> = panel_context
      .frame_times
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .read(GameRenderCommands::SPAN);
    let mut lines: Vec<String> = DevtoolsReadout::get_lines(
      panel_context.frame_report.as_deref(),
      GameFrameTimesSummary::of(times).map(|summary| summary.p99),
      panel_context
        .process_memory
        .map(DevtoolsProcessMemory::from)
        .unwrap_or_default(),
    );

    lines.extend(GameReadoutLines::create_frame_lines(&status));
    // What the loop's ticks cost, under the game's own lines, read from what the loop publishes beside its pace.
    lines.extend(
      panel_context
        .game_loop
        .map(|game_loop| GameTickTimes::read(game_loop).create_readout_line()),
    );
    // What the main thread's work costs, under the loop's, kept on this thread; shown while the level opens too.
    lines.extend(panel_context.main_times.map(GameMainTimes::create_readout_line));

    let camera: Vec<String> = GameReadoutLines::create_camera_lines(&status);

    // Each open panel filled, never waiting, and lent to the build; each shut one let go of.
    {
      xrf_profiler::scope!("devtools panels");
      self.sources.fill(open, &panel_context);
    }

    // What the tools draw into the view, what the panels outline and the actor's marker among it, sent only as it
    // changes.
    self.drawing.update(
      context.view,
      &GameDrawContext {
        kinds: &status.view.drawn,
        debug_view: status.view.debug_view,
        outline: self.sources.find_outline(),
        game_loop: panel_context.game_loop,
        latest: status.get_latest(),
        object_visuals: context.flow.get_running().map(GameRunning::get_object_visuals),
        is_actor_view_target: status.view.view_target == GameViewTarget::Actor,
        settings: context.settings.get(),
        now,
      },
    );

    // The menu bar is filled only while tools mode shows it.
    let holds: OverlayHolds = self.read_holds(context);

    if holds.is_tools {
      self.menu_bar.fill(&GameMenuBarContext {
        open,
        drawn: &status.view.drawn,
        debug_view: status.view.debug_view,
        pace: status.get_sim_state(),
        view_target: &status.view.view_target,
        is_window_input: status.is_window_input,
      });
    }

    // The main menu is filled only while it shows: with no game, or over one it holds.
    let is_menu: bool = holds.is_menu;

    let is_over_game: bool = status.game.is_some();

    if is_menu {
      self
        .main_menu
        .fill(is_over_game, context.get_saves(), self.host.get_images());
    } else {
      self.main_menu.close_saves();
    }

    // The player's HUD over the actor's own view, never over the menu or a view taken elsewhere, its crosshair opened
    // through the lens the world is drawn with: the firearm in hand from the frame, the rest from the models the
    // running game subscribes to.
    let half_width_tangent: f32 = Self::get_half_width_tangent(context.window);
    let latest: Option<&GameFrame> = status.get_latest().map(|latest| &latest.state);
    let running: Option<&GameRunning> = context.flow.get_running();
    let weapon: Option<Arc<LoopModel<Option<GameWeaponModel>>>> =
      running.and_then(|running| running.get_hud_models().get_weapon());
    let condition: Option<Arc<LoopModel<Option<GameConditionModel>>>> =
      running.and_then(|running| running.get_hud_models().get_condition());
    let carried: Option<Arc<LoopModel<GameInventoryModel>>> =
      running.and_then(|running| running.get_hud_models().get_inventory());
    let searched: Option<Arc<LoopModel<Option<GameSearchModel>>>> = running.and_then(GameRunning::get_search);
    let carried_model: Option<&GameInventoryModel> = carried.as_ref().map(|carried| &carried.model);
    let searched_model: Option<&GameSearchModel> = searched.as_ref().and_then(|searched| searched.model.as_ref());
    let hud: Option<UiHud> = running
      .filter(|_| !is_menu && status.view.view_target == GameViewTarget::Actor)
      .and_then(|running| {
        GameHud::create(
          GameHudFrame {
            hand: latest.and_then(|frame| frame.hand.as_ref()),
            weapon: weapon.as_ref().and_then(|weapon| weapon.model.as_ref()),
            condition: condition.as_ref().and_then(|condition| condition.model.as_ref()),
            quick: carried_model.map_or(&[], |carried| &carried.quick),
          },
          (running.get_crosshair(), half_width_tangent),
        )
      });
    // The open window over the models it shows, whatever the view, as the key that opened it is the player's: the
    // inventory, or a holder searched while its model is not refused.
    let screen: Option<GameScreen> = running.filter(|_| !is_menu).and_then(GameRunning::get_screen);
    let inventory: Option<UiInventory> =
      carried_model
        .filter(|_| screen == Some(GameScreen::Inventory))
        .map(|carried| {
          GameInventoryWindow::create(carried, host.map(|host| host.get_items().as_ref()), &self.item_icons)
        });
    let search: Option<UiSearch> = match screen {
      Some(GameScreen::Search { .. }) => searched_model
        .zip(carried_model)
        .map(|(searched, carried)| GameSearchWindow::create(searched, carried)),
      _ => None,
    };
    let mut overlay: Option<GamePlayerOverlay> =
      (hud.is_some() || inventory.is_some() || search.is_some()).then(|| GamePlayerOverlay {
        hud,
        inventory,
        search,
        asked: Vec::new(),
      });

    let (main_menu, saves): (Option<&mut UiMainMenu>, Option<&mut UiSaves>) = match is_menu {
      true => {
        let (main_menu, saves) = self.main_menu.lend();

        (Some(main_menu), saves)
      }
      false => (None, None),
    };
    let game_side: Duration = now.elapsed();
    let frame: OverlayFrame = {
      xrf_profiler::scope!("overlay build");

      self.host.build(GameOverlayBuild {
        overlay: OverlayBuild {
          view: Self::read_view(context.window),
          holds,
          loading: context.flow.get_loading_view(),
          notice: context.window_input.get_notice(),
          // Held, stepping or not; the main menu says its own pause, dimming the game it holds.
          is_paused: !is_menu && status.get_sim_state().is_some_and(|pace| !pace.is_running()),
        },
        frame: &lines,
        camera: &camera,
        panels: self.sources.get_views_mut(open),
        menu_bar: Some(self.menu_bar.lend_menu_bar()),
        main_menu,
        saves,
        player: overlay.as_mut(),
      })
    };

    // What the window was clicked for, read against the models it showed, sent as the player's commands, refused only
    // as every player command is, or by the inventory, which the loop logs; its close button closes it.
    if let Some(overlay) = overlay {
      if overlay.asked.iter().any(|ask| ask.is_close()) {
        self.close_screen(context);
      }

      for command in overlay
        .asked
        .into_iter()
        .flat_map(|ask| Self::read_window_ask(ask, carried_model, searched_model))
      {
        context.send_player(GameControl::Inventory(command));
      }
    }

    // A window's close button shut these in the build; what the panels and the menu bar asked in it runs after, its
    // answers shown in the drawer and toasted while it is shut, then what the main menu asked, toasted on failure.
    if let Some(panels) = context.extensions.get_mut::<GamePanels>() {
      panels.close(self.host.get_devtools_mut().get_panels_mut().take_closed());
    }

    for ask in self.sources.take_asks().into_iter().chain(self.menu_bar.take_asks()) {
      ask.run(context);
    }

    for line in self.main_menu.take_asked(is_over_game) {
      context.run_console(&line, GameConsoleSource::Menu);
    }

    context.view.draw_ui_overlay(frame);

    if let Some(text) = self.host.take_copied() {
      context.window.get_clipboard_mut().write(&text);
    }

    if let Some(main_times) = context.extensions.get_mut::<GameMainTimes>() {
      main_times.record_build(now, game_side, self.host.get_build_times());
    }
  }

  /// Returns the next build time: now before the first, else a period after the last.
  fn get_due(&self) -> Option<Instant> {
    Some(self.sent.map_or_else(Instant::now, |sent| sent + self.get_period()))
  }
}
