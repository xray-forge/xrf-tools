use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_command::{CommandDeclaration, CommandRefusal};
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::{LoopFrame, LoopModel, LoopPace};
use xrf_game_overlay::{
  OverlayBuild, OverlayCopy, OverlayFrame, OverlayHold, OverlayHolds, OverlayHost, OverlayTaken, OverlayToast,
  OverlayView,
};
use xrf_game_platform::{PlatformEvent, PlatformSize, PlatformWindow};
use xrf_game_server::{
  GameFlowStage, GameLoadArguments, GameLoadCommand, GamePauseArguments, GamePauseCommand, GameRunHost,
  GameSaveArguments, GameSaveCommand, GameSimulation,
};
use xrf_game_state::{
  GameConditionModel, GameControl, GameFrame, GameInventoryModel, GameSearchModel, GameWeaponModel,
};
use xrf_game_ui::{UiHud, UiInventory, UiMainMenu, UiSaves, UiSearch};
use xrf_world::WorldHostCamera;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::hud::game_hud::GameHud;
use crate::hud::game_hud_frame::GameHudFrame;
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
use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::screen::game_screen::GameScreen;
use crate::screen::game_search_window::GameSearchWindow;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::view::game_view_target::GameViewTarget;

/// The overlay as the game runs it, above every other layer: the one egui host (`OverlayHost`) showing toasts, the
/// window input notice, the paused banner, the loading view, the main menu, the player's HUD (`GameHud`) and screens,
/// the player's keys beside the bindings (quick save and load, the screenshot, Pause), and what the developer tools it
/// is assembled with lend through their hooks (`GameOverlayTools`), naming none of them: a development run's, a
/// release run's `()`. It takes keyboard and mouse while anything holds them: the player's screen
/// (`GameRunning::get_screen`), the main menu (`GameLayerContext::is_menu_open`) or a hold of the tools', each read from its
/// owner when asked. It builds about 30 times a second, sooner after input.
pub struct GameOverlay {
  host: OverlayHost,
  /// The tools lent each phase; `()` for none.
  tools: Box<dyn GameOverlayTools>,
  /// What held input when last read, to tell the layers below when it seizes or lets go.
  held: OverlayHolds,
  /// Last send time; `None` before the first.
  sent: Option<Instant>,
  /// Whether input arrived since the last send.
  is_changed: bool,
  /// Main menu source, owning the main menu.
  main_menu: GameMainMenu,
  /// Item pictures leased for the player's screens and lent to the tools.
  item_icons: GameItemIcons,
}

impl GameOverlay {
  /// Build period, about 30 times a second.
  const PERIOD: Duration = Duration::from_millis(33);

  /// Build period after input, about a 120 Hz frame, so keys answer at once without building per mouse event.
  const INPUT_PERIOD: Duration = Duration::from_millis(8);

  /// Creates the layer over `tools`, the host set up as they ask.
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

  /// Runs the line a player's key beside the bindings asks by `event` under `holds` (`create_key_line`), returning
  /// whether it was one. None runs while the drawer has the keyboard, as X-Ray's console takes its keys, nor where no
  /// game runs; over the menu only the screenshot runs, as X-Ray takes no quick key and no pause from its menu.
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

  /// Creates the line a player's key `press` runs beside the bindings, one every run holds (`create_release_line`):
  /// quick save and quick load, `save` and `load` with no name; the screenshot, with the tools while tools mode shows
  /// them (`is_tools`), else of the world alone (`GameScreenshotKind::of_key`); and Pause's `pause`. `None` for another
  /// key, and for a line refused, which only a declaration past its own bounds makes, logged as the error it is.
  pub fn create_key_line(press: GameBindingPress, is_tools: bool) -> Option<String> {
    let line: Result<String, CommandRefusal> = match press {
      GameBindingPress::QuickSave => GameSaveCommand::create_release_line(&GameSaveArguments { name: None }),
      GameBindingPress::QuickLoad => GameLoadCommand::create_release_line(&GameLoadArguments { name: None }),
      GameBindingPress::Screenshot => GameScreenshotCommand::create_kind_line(GameScreenshotKind::of_key(is_tools)),
      GameBindingPress::Pause => GamePauseCommand::create_release_line(&GamePauseArguments { switch: None }),
      _ => return None,
    };

    line
      .inspect_err(|refusal| log::error!("The line of the key {press:?} is refused: {refusal}"))
      .ok()
  }

  /// Reads what holds input from each owner: the screen from the game running, the main menu from the flow, and the
  /// tools' own from the tools.
  fn read_holds(&self, context: &GameLayerContext<'_>) -> OverlayHolds {
    let holds: OverlayHolds = OverlayHolds {
      is_drawer: false,
      is_tools: false,
      is_screen: context
        .flow
        .get_running()
        .is_some_and(|running| running.get_screen().is_some()),
      is_menu: context.is_menu_open(),
    };

    self.tools.hold(holds)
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
      running.close_screen();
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
  /// Handles `event`: the tools' keys first, whatever holds, then the player's keys beside the bindings, and all input
  /// while anything holds it, seizing or releasing input as holds open or close. Escape closes the hold in front: the
  /// tools close theirs, the player's screen closes here, and the menu runs `menu off`.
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

    // The inventory key closes the screen it opened while keys reach it, read by the player's bindings as the player
    // layer read it; typed into the drawer over it, it is the drawer's.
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

    // The clipboard is read only for a paste, here on the main thread, as SDL keeps it.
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
      // Only over a game played: with none the menu is all there is.
      OverlayTaken::CloseAsked(OverlayHold::Menu) if context.server.get_stage() == GameFlowStage::Playing => {
        match GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(false) }) {
          Ok(line) => {
            context.run_console(&line, GameConsoleSource::Key);
          }
          Err(refusal) => log::error!("Escape's line closing the menu is refused: {refusal}"),
        }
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
    let is_menu: bool = context.is_menu_open();

    if let Some(running) = context.flow.get_running_mut() {
      let is_gone: bool = running.is_screen_gone();

      if is_menu || is_gone {
        running.close_screen();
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

  /// Takes the loading picture.
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    if let Some(picture) = context.flow.take_loading_picture() {
      self.host.set_loading_picture(&picture);
    }

    Ok(())
  }

  /// Shows the lines answered, then builds and draws the layer when its period passed or after input: the tools'
  /// part first, then the main menu, the HUD and the player's screen, or the loading view while the level loads.
  fn draw(&mut self, context: &mut GameLayerContext<'_>) {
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

    // Item pictures the last build drew, asked of the worker or leased as decoded, for the tools and screens alike.
    {
      let host: Option<&GameRunHost<GamePresentationLoad>> = context.server.get_host();

      self.item_icons.update(
        host.map(|host| host.parts.get_items()),
        || host.and_then(|host| host.game.get_file_system().search().ok()),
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

    // The main menu is filled only while it shows: with no game, or over one it holds.
    let holds: OverlayHolds = self.read_holds(context);
    let is_menu: bool = holds.is_menu;
    let host: Option<&Arc<GamePresentationHost>> = context.server.get_host().map(|host| &host.parts);
    let running: Option<&GameRunning> = context.flow.get_running();
    let simulation: Option<&GameSimulation> = context.server.get_simulation();
    let is_over_game: bool = running.is_some();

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
    let pace: Option<LoopPace> = simulation.map(GameSimulation::get_pace);
    let is_actor_view: bool = context.flow.get_camera_manager().get_view_target() == GameViewTarget::Actor;
    let latest: Option<Arc<LoopFrame<GameFrame>>> = simulation
      .and_then(|simulation| simulation.get_loop().get_snapshots().read(now))
      .map(|frames| frames.latest);
    let weapon: Option<Arc<LoopModel<Option<GameWeaponModel>>>> =
      running.and_then(|running| running.get_hud_models().get_weapon());
    let condition: Option<Arc<LoopModel<Option<GameConditionModel>>>> =
      running.and_then(|running| running.get_hud_models().get_condition());
    let carried: Option<Arc<LoopModel<GameInventoryModel>>> =
      running.and_then(|running| running.get_hud_models().get_inventory());
    let searched: Option<Arc<LoopModel<Option<GameSearchModel>>>> = running.and_then(GameRunning::get_search);
    let carried_model: Option<&GameInventoryModel> = carried.as_ref().map(|carried| &carried.model);
    let searched_model: Option<&GameSearchModel> = searched.as_ref().and_then(|searched| searched.model.as_ref());
    let hud: Option<UiHud> = running.filter(|_| !is_menu && is_actor_view).and_then(|running| {
      GameHud::create(
        GameHudFrame {
          hand: latest.as_deref().and_then(|frame| frame.state.hand.as_ref()),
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

      GameOverlayContent {
        tools: self.tools.lend(),
        main_menu,
        saves,
        player: overlay.as_mut(),
      }
      .build(
        &mut self.host,
        OverlayBuild {
          view: Self::read_view(context.window),
          holds,
          loading: context.flow.get_loading_view(),
          notice: context.window_input.get_notice(),
          // Held, stepping or not; the main menu says its own pause, dimming the game it holds.
          is_paused: !is_menu && pace.is_some_and(|pace| !pace.is_running()),
        },
      )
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

    for line in self.main_menu.take_asked(is_over_game) {
      context.run_console(&line, GameConsoleSource::Menu);
    }

    context.view.draw_ui_overlay(frame);

    // A field's selection is copied here; a copy with none selected is the tools' to answer, with what their drawer
    // shows.
    let is_copy_unselected: bool = match self.host.take_copied() {
      Some(OverlayCopy::Text(text)) => {
        context.window.get_clipboard_mut().write(&text);

        false
      }
      Some(OverlayCopy::Unselected) => true,
      None => false,
    };

    // What the tools' panels and menu bar asked in the build runs last, its answers shown in the drawer and toasted
    // while it is shut.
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

  /// Returns the next build time: now before the first, else a period after the last.
  fn get_due(&self) -> Option<Instant> {
    Some(self.sent.map_or_else(Instant::now, |sent| sent + self.get_period()))
  }
}
