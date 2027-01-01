use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_command::{CommandArgumentError, CommandDeclaration};
use xrf_game_contract::PlayerLens;
use xrf_game_inventory::HolderSearch;
use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_objects::ObjectId;
use xrf_game_overlay::{
  OverlayBuild, OverlayCopy, OverlayFrame, OverlayHold, OverlayHolds, OverlayHost, OverlayTaken, OverlayToast,
  OverlayView,
};
use xrf_game_platform::{PlatformEvent, PlatformSize, PlatformWindow};
use xrf_game_server::{
  GameFlowStage, GameLoadArguments, GameLoadCommand, GamePauseArguments, GamePauseCommand, GameRunHost,
  GameSaveArguments, GameSaveCommand, GameSimulation,
};
use xrf_game_state::{GameFrame, GamePauseReason, GameRules};
use xrf_game_ui::{UiItemPictureView, UiMainMenu, UiSaves};

use crate::catalog::game_item_icons::GameItemIcons;
use crate::catalog::game_item_icons_request::GameItemIconsRequest;
use crate::catalog::game_item_icons_source::GameItemIconsSource;
use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::overlay::game_overlay_built::GameOverlayBuilt;
use crate::overlay::game_overlay_content::GameOverlayContent;
use crate::overlay::game_overlay_lent::GameOverlayLent;
use crate::overlay::game_overlay_tools::GameOverlayTools;
use crate::play::game_running::GameRunning;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_main_menu_source::GameMainMenuSource;
use crate::screen::game_player_frame::GamePlayerFrame;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::screen::game_player_request::GamePlayerRequest;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::view::game_view_target::GameViewTarget;

/// Top layer of the game, which owns the one egui host (`OverlayHost`) over the view.
///
/// It shows toasts, the window input notice, the paused banner, the loading view, the main menu, the player's HUD and
/// screens (`GamePlayerScreens`), and the parts the developer tools add through `GameOverlayTools`. It also handles the
/// player's quick save, quick load, screenshot and pause keys.
///
/// It takes keyboard and mouse while the player's screen, the main menu or the tools hold them. It builds about 30
/// times a second, sooner after input.
pub struct GameOverlay {
  host: OverlayHost,
  /// Developer tools; `()` for none.
  tools: Box<dyn GameOverlayTools>,
  /// Holders of input at the last read, to tell the layers below when input is seized or released.
  held: OverlayHolds,
  /// Time of the last build; `None` before the first.
  sent: Option<Instant>,
  /// Whether input arrived since the last build.
  is_changed: bool,
  /// Main menu.
  main_menu: GameMainMenu,
  /// Item pictures of the player's screens and the tools.
  item_icons: GameItemIcons,
}

impl GameOverlay {
  /// Build period, about 30 times a second.
  const PERIOD: Duration = Duration::from_millis(33);

  /// Build period after input, about a 120 Hz frame, so keys show at once without a build per mouse event.
  const INPUT_PERIOD: Duration = Duration::from_millis(8);

  /// Creates the layer over `tools`, with the host set up by them.
  pub fn new(tools: Box<dyn GameOverlayTools>) -> Self {
    Self {
      host: OverlayHost::new(tools.get_setup()),
      tools,
      held: OverlayHolds::default(),
      sent: None,
      is_changed: false,
      main_menu: GameMainMenu::default(),
      item_icons: GameItemIcons::default(),
    }
  }

  /// Runs the line of a player's key outside the bindings (`create_key_line`), returning whether `event` was one.
  ///
  /// No key runs without a game or while the drawer has the keyboard, as in X-Ray's console. Over the menu only the
  /// screenshot runs, as in X-Ray's.
  fn run_key_line(event: &PlatformEvent, context: &mut GameLayerContext<'_>, holds: OverlayHolds) -> bool {
    if holds.is_drawer {
      return false;
    }

    let Some(press) = context.flow.get_running().and_then(|running| running.read_input(event)) else {
      return false;
    };
    let source: GameConsoleSource = match press {
      GameBindingPress::Screenshot => GameConsoleSource::Screenshot,
      _ if holds.is_menu => return false,
      GameBindingPress::QuickSave | GameBindingPress::QuickLoad => GameConsoleSource::Save,
      _ => GameConsoleSource::Key,
    };
    let Some(line) = Self::create_key_line(press, holds.is_tools) else {
      return false;
    };

    context.run_console(&line, source);

    true
  }

  /// Creates the console line of the key `press`: `save`, `load`, `screenshot` or `pause`, which every run accepts.
  ///
  /// The screenshot includes the tools when `is_tools` (`GameScreenshotKind::of_key`). Other keys return `None`, and so
  /// does a refused line, which is logged and only a wrong command declaration causes.
  pub fn create_key_line(press: GameBindingPress, is_tools: bool) -> Option<String> {
    let line: Result<String, CommandArgumentError> = match press {
      GameBindingPress::QuickSave => GameSaveCommand::create_release_line(&GameSaveArguments { name: None }),
      GameBindingPress::QuickLoad => GameLoadCommand::create_release_line(&GameLoadArguments { name: None }),
      GameBindingPress::Screenshot => GameScreenshotCommand::create_kind_line(GameScreenshotKind::of_key(is_tools)),
      GameBindingPress::Pause => GamePauseCommand::create_release_line(&GamePauseArguments { switch: None }),
      _ => return None,
    };

    line
      .inspect_err(|error| log::error!("The line of the key {press:?} is refused: {error}"))
      .ok()
  }

  /// Reads the current holders of input: the player's screen, the main menu and the tools.
  fn read_holds(&self, context: &GameLayerContext<'_>) -> OverlayHolds {
    let holds: OverlayHolds = OverlayHolds {
      is_drawer: false,
      is_tools: false,
      is_screen: context
        .flow
        .get_running()
        .is_some_and(|running| running.get_screens().is_open()),
      is_menu: context.is_menu_open(),
    };

    self.tools.hold(holds)
  }

  /// Reads the holders of input again and returns whether input was seized, released or neither since the last read.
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

  /// Returns the tangent of half the world lens's horizontal field of view in `window`, without a sight.
  fn get_half_width_tangent(window: &PlatformWindow) -> f32 {
    let PlatformSize { width, height } = window.get_size();
    let aspect: f32 = if height == 0 { 1.0 } else { width as f32 / height as f32 };

    (PlayerLens::FIELD_OF_VIEW.to_radians() / 2.0).tan() * aspect
  }

  /// Closes the player's open screen, returning input to the game.
  fn close_screen(&mut self, context: &mut GameLayerContext<'_>) {
    if let Some(running) = context.flow.get_running_mut() {
      running.get_screens_mut().close();
    }

    self.is_changed = true;
  }

  /// Opens the window that searches the item of raw id `item`, as a bag, in place of the open screen. An id that is no
  /// longer one opens nothing.
  fn open_item(context: &mut GameLayerContext<'_>, item: u64) {
    if let Some(running) = context.flow.get_running_mut()
      && let Some(simulation) = context.server.get_simulation()
      && let Some(holder) = ObjectId::of_raw(item)
    {
      let owner: ObjectId = simulation.get_player();

      running
        .get_screens_mut()
        .open_search(HolderSearch { owner, holder }, simulation.get_loop());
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
  /// Handles `event`: the tools' keys first, then the player's keys outside the bindings, then all input while anything
  /// holds it.
  ///
  /// Escape closes the front holder: the tools close theirs, the player's screen closes here, and the menu runs
  /// `menu off`.
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputReply {
    if self.tools.take_event(
      event,
      GameOverlayLent {
        host: &mut self.host,
        context,
      },
    ) {
      self.is_changed = true;

      return self.settle_holds(context);
    }

    let holds: OverlayHolds = self.read_holds(context);

    if Self::run_key_line(event, context, holds) {
      return GameInputReply::Handled;
    }

    // The inventory key also closes the screen it opened, unless the drawer over it has the keyboard.
    if holds.get_front() == Some(OverlayHold::Screen)
      && context.flow.get_running().and_then(|running| running.read_input(event)) == Some(GameBindingPress::Inventory)
    {
      self.close_screen(context);

      return self.settle_holds(context);
    }

    let taken: OverlayTaken = self.host.take(event, Self::read_view(context.window), holds);

    if taken == OverlayTaken::Passed {
      return GameInputReply::Unhandled;
    }

    self.is_changed = true;

    // The clipboard is read only for a paste, and on the main thread, as SDL requires.
    if self.host.take_paste_asked()
      && let Some(text) = context.window.get_clipboard_mut().read()
    {
      self.host.paste(text);
    }

    match taken {
      OverlayTaken::CloseAsked(hold @ (OverlayHold::Drawer | OverlayHold::Tools)) => self.tools.close(
        hold,
        GameOverlayLent {
          host: &mut self.host,
          context,
        },
      ),
      OverlayTaken::CloseAsked(OverlayHold::Screen) => self.close_screen(context),
      // Without a game, the menu cannot close.
      OverlayTaken::CloseAsked(OverlayHold::Menu) if context.server.get_stage() == GameFlowStage::Playing => {
        match GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(false) }) {
          Ok(line) => {
            context.run_console(&line, GameConsoleSource::Key);
          }
          Err(error) => log::error!("Escape's line closing the menu is refused: {error}"),
        }
      }
      _ => {}
    }

    self.settle_holds(context)
  }

  /// Follows changes of the holders by a console line, a lower layer's key or the flow, seizing or releasing input.
  ///
  /// Opening the menu closes the player's screen. A search window also closes once its holder is out of reach (X-Ray's
  /// `CUIActorMenu::CheckDistance`) or refused by the search rule.
  fn settle_input(&mut self, context: &mut GameLayerContext<'_>) -> GameInputReply {
    let is_menu: bool = context.is_menu_open();

    if let Some(running) = context.flow.get_running_mut() {
      running.get_screens_mut().settle(is_menu);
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

  /// Takes the loading picture.
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    if let Some(picture) = context.flow.take_loading_picture() {
      self.host.set_loading_picture(&picture);
    }

    Ok(())
  }

  /// Shows the answered lines, then builds and draws the overlay when it is due.
  ///
  /// The tools' part is prepared first, then the main menu, the HUD and the player's screen, or the loading view while
  /// a level loads.
  fn draw(&mut self, context: &mut GameLayerContext<'_>) {
    let shown: Vec<GameConsoleShown> = context.take_console_lines();

    // Only the last tools' line toasts, and the host shows it only while the drawer is shut.
    if let Some(toast) = shown.iter().rev().find_map(|shown| shown.create_toast(Instant::now())) {
      self.host.toast(toast);
      self.is_changed = true;
    }

    // A game that did not open returns to the menu, which shows the reason.
    if let Some(failure) = context.flow.take_failure() {
      self.host.toast(OverlayToast {
        line: failure,
        is_failed: true,
        at: Instant::now(),
      });
      self.is_changed = true;
    }

    if self.tools.show_lines(shown) {
      self.is_changed = true;
    }

    let now: Instant = Instant::now();
    let period: Duration = self.get_period();

    if self.sent.is_some_and(|sent| now.duration_since(sent) < period) {
      return;
    }

    xrf_profiler::scope!("overlay draw");

    self.sent = Some(now);
    self.is_changed = false;

    // Requests the item pictures the last build drew and leases the finished ones.
    {
      let host: Option<&GameRunHost<GamePresentationLoad>> = context.server.get_host();

      self.item_icons.update(
        host.map(|host| GameItemIconsSource {
          catalog: host.parts.get_items(),
          files: host.game.get_file_system(),
          shader_overrides: host.parts.get_shader_overrides(),
        }),
        GameItemIconsRequest::new(
          &context.settings.get().interface.item_pictures,
          UiItemPictureView::get_density(Self::read_view(context.window).get_scale()),
        ),
        context.view,
        self.host.get_images(),
      );
    }

    self.tools.prepare(
      GameOverlayLent {
        host: &mut self.host,
        context,
      },
      &self.item_icons,
      now,
    );

    // The main menu is filled only while it shows.
    let holds: OverlayHolds = self.read_holds(context);
    let is_menu: bool = holds.is_menu;
    let host: Option<&Arc<GamePresentationHost>> = context.server.get_host().map(|host| &host.parts);
    let running: Option<&GameRunning> = context.flow.get_running();
    let simulation: Option<&GameSimulation> = context.server.get_simulation();
    let is_over_game: bool = running.is_some();
    let pace: Option<LoopPace> = simulation.map(GameSimulation::get_pace);
    let is_paused: bool = pace.as_ref().is_some_and(GamePauseReason::is_held_by_request);
    let mut lines: Vec<String> = Vec::new();

    if is_menu {
      let rules: Option<GameRules> = simulation.and_then(GameSimulation::get_rules);

      self.main_menu.fill(&GameMainMenuSource {
        is_over_game,
        definitions: context.server.get_host().map(|host| &**host.game.get_definitions()),
        rules: rules.as_ref(),
        is_replaying: simulation.is_some_and(|simulation| simulation.get_loop().is_replaying()),
        saves: context.get_saves(),
        images: self.host.get_images(),
      });
    } else {
      let is_loading: bool = context.server.get_stage() == GameFlowStage::Loading;

      lines.extend(self.main_menu.close(is_loading, is_paused));
    }

    let latest: Option<Arc<LoopFrame<GameFrame>>> = simulation
      .and_then(|simulation| simulation.get_loop().get_snapshots().read(now))
      .map(|frames| frames.latest);
    let mut player: Option<GamePlayerOverlay> = running.and_then(|running| {
      running.get_screens().create_overlay(GamePlayerFrame {
        hand: latest.as_deref().and_then(|frame| frame.state.hand.as_ref()),
        is_menu,
        is_actor_view: context.flow.get_camera_manager().get_view_target() == GameViewTarget::Actor,
        visibility: context.flow.get_hud_visibility(),
        half_width_tangent: Self::get_half_width_tangent(context.window)
          / context.flow.get_camera_manager().get_magnification(),
        catalog: host.map(|host| host.get_items().as_ref()),
        icons: &self.item_icons,
      })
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

      GameOverlayContent {
        tools: self.tools.lend(),
        main_menu,
        saves,
        player: player.as_mut(),
      }
      .build(
        &mut self.host,
        OverlayBuild {
          view: Self::read_view(context.window),
          holds,
          loading: context.flow.get_loading_view(),
          notice: context.window_input.get_notice(),
          // The main menu shows its own pause, so the banner is left out over it.
          is_paused: !is_menu && is_paused,
        },
      )
    };

    // A refused command is logged by the loop.
    for request in player.into_iter().flat_map(|player| player.asked) {
      match request {
        GamePlayerRequest::Control(control) => {
          context.send_player(control);
        }
        GamePlayerRequest::Open(item) => Self::open_item(context, item),
        GamePlayerRequest::Close => self.close_screen(context),
      }
    }

    lines.extend(self.main_menu.take_asked(is_over_game));

    for line in lines {
      context.run_console(&line, GameConsoleSource::Menu);
    }

    context.view.draw_ui_overlay(frame);

    // A field's selection is copied here; a copy without one is passed to the tools, which copy rows of their drawer.
    let is_copy_unselected: bool = match self.host.take_copied() {
      Some(OverlayCopy::Text(text)) => {
        context.window.get_clipboard_mut().write(&text);

        false
      }
      Some(OverlayCopy::Unselected) => true,
      None => false,
    };

    // The tools' requests of this build run last; their answers show in the drawer, or as a toast while it is shut.
    if self.tools.finish(
      GameOverlayLent {
        host: &mut self.host,
        context,
      },
      GameOverlayBuilt {
        began: now,
        game_side,
        is_copy_unselected,
      },
    ) {
      self.is_changed = true;
    }
  }

  /// Returns the time of the next build: now before the first, else one period after the last.
  fn get_due(&self) -> Option<Instant> {
    Some(self.sent.map_or_else(Instant::now, |sent| sent + self.get_period()))
  }
}
