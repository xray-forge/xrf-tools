//! The player's screens over a game's loop with no window: what opens, covers and closes them, what one build of them
//! shows, and their clicks gathered over a build's passes.

use std::time::{Duration, Instant};

use xrf_game_inventory::{HolderSearch, Inventory, InventoryCommand};
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{ObjectBox, ObjectId};
use xrf_game_overlay::OverlayCorners;
use xrf_game_state::fixtures::fixture_states::{drawn_rifle, player_id, start_loop};
use xrf_game_state::{GameCommand, GameControl, GameEvent, GameHandFrame, GameState, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_player_frame::GamePlayerFrame;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::screen::game_player_screens::GamePlayerScreens;
use crate::screen::game_player_window::GamePlayerWindow;
use crate::tests::fixtures::{armed_game, inventory_box, rifle_in};

/// How long a test waits for the loop.
const WAIT: Duration = Duration::from_secs(10);

/// The player's screens over a running loop, beside an open box holding a rifle.
struct ScreensGame {
  game_loop: GameLoop<GameState>,
  screens: GamePlayerScreens,
  /// The box.
  holder: ObjectId,
  icons: GameItemIcons,
  visibility: GameHudVisibility,
}

impl ScreensGame {
  /// Starts the game, its screens subscribed and none open.
  fn start() -> Self {
    let mut game: GameState = armed_game();
    let holder: ObjectId = inventory_box(&mut game, ObjectBox::default(), 1.0);

    rifle_in(&mut game, holder);

    let game_loop: GameLoop<GameState> = start_loop(game, LoopSession::default());
    let screens: GamePlayerScreens = GamePlayerScreens::new(GameCrosshairConfig::default(), &game_loop, player_id());

    Self {
      game_loop,
      screens,
      holder,
      icons: GameItemIcons::default(),
      visibility: GameHudVisibility::default(),
    }
  }

  /// Tells the screens `owner` searches `holder`.
  fn tell_search(&mut self, owner: ObjectId, holder: ObjectId) {
    self.screens.take_event(
      &GameEvent::Search(HolderSearch { owner, holder }),
      &self.game_loop,
      player_id(),
    );
  }

  /// Creates the overlay of the actor's view over the game, `hand` drawn.
  fn create_overlay(&self, hand: Option<&GameHandFrame>) -> Option<GamePlayerOverlay> {
    self.screens.create_overlay(self.frame(hand))
  }

  /// The facts of the actor's view over the game, `hand` drawn.
  fn frame<'a>(&'a self, hand: Option<&'a GameHandFrame>) -> GamePlayerFrame<'a> {
    GamePlayerFrame {
      hand,
      is_menu: false,
      is_actor_view: true,
      visibility: &self.visibility,
      half_width_tangent: 1.0,
      catalog: None,
      icons: &self.icons,
    }
  }

  /// Waits until the open screen's window has its models, returning its overlay.
  fn wait_window(&self) -> GamePlayerOverlay {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      if let Some(overlay) = self.create_overlay(None).filter(|overlay| overlay.window.is_some()) {
        return overlay;
      }

      assert!(Instant::now() < deadline, "the window never had its models");
      std::thread::sleep(Duration::from_millis(1));
    }
  }

  /// Settles the screens with no menu until none is open.
  fn wait_closed(&mut self) {
    let deadline: Instant = Instant::now() + WAIT;

    while self.screens.is_open() {
      assert!(Instant::now() < deadline, "the screen never closed");
      std::thread::sleep(Duration::from_millis(1));
      self.screens.settle(false);
    }
  }
}

#[test]
fn one_screen_is_open_at_a_time_the_players_own_search_alone_opening_its_window() {
  let mut game: ScreensGame = ScreensGame::start();
  let searched: ObjectId = game.holder;

  assert!(!game.screens.is_open());

  game.tell_search(ObjectId::of_index(0), searched);

  assert!(!game.screens.is_open(), "another creature's search opens nothing");

  game.screens.open_inventory();

  assert!(matches!(
    game.wait_window().window,
    Some(GamePlayerWindow::Inventory(_))
  ));

  game.tell_search(player_id(), searched);

  match game.wait_window().window {
    Some(GamePlayerWindow::Search { holder, search }) => {
      assert_eq!(holder, searched);
      assert_eq!(search.searched.len(), 1, "the rifle in the box");
    }
    other => panic!("the search takes the inventory's place, not {other:?}"),
  }

  game.screens.open_inventory();

  assert!(matches!(
    game.wait_window().window,
    Some(GamePlayerWindow::Inventory(_))
  ));

  game.screens.close();

  assert!(!game.screens.is_open());
  assert!(game.create_overlay(None).is_none_or(|overlay| overlay.window.is_none()));
}

#[test]
fn the_hud_shows_over_the_actors_view_alone_a_window_over_any_and_neither_under_the_menu() {
  let mut game: ScreensGame = ScreensGame::start();
  let hand: GameHandFrame = drawn_rifle();

  game.screens.open_inventory();
  game.wait_window();

  let shown = |frame: GamePlayerFrame<'_>| {
    game
      .screens
      .create_overlay(frame)
      .map(|overlay| (overlay.hud.is_some(), overlay.window.is_some()))
  };
  let frame: GamePlayerFrame<'_> = game.frame(Some(&hand));

  assert_eq!(shown(frame), Some((true, true)));
  assert_eq!(
    shown(GamePlayerFrame {
      is_actor_view: false,
      ..frame
    }),
    Some((false, true))
  );
  assert_eq!(shown(GamePlayerFrame { is_menu: true, ..frame }), None);
}

#[test]
fn the_hud_leaves_out_each_part_hidden_and_goes_with_all_of_them_while_a_window_stays() {
  let mut game: ScreensGame = ScreensGame::start();
  let hand: GameHandFrame = drawn_rifle();

  game.screens.open_inventory();
  game.wait_window();

  let deadline: Instant = Instant::now() + WAIT;

  // The condition's model comes in its own time.
  while game
    .create_overlay(Some(&hand))
    .and_then(|overlay| overlay.hud)
    .is_none_or(|hud| hud.bars.is_empty())
  {
    assert!(Instant::now() < deadline, "the HUD never had its condition");
    std::thread::sleep(Duration::from_millis(1));
  }

  for (hidden, expected) in [
    (&[][..], Some((true, true))),
    (&[GameHudPart::Weapon], Some((true, true))),
    (&[GameHudPart::Crosshair], Some((false, true))),
    (&[GameHudPart::Indicators], Some((true, false))),
    (&GameHudPart::ALL, None),
  ] {
    game.visibility.set_shown(&GameHudPart::ALL, true);
    game.visibility.set_shown(hidden, false);

    let overlay: GamePlayerOverlay = game.create_overlay(Some(&hand)).expect("the window");
    let shown: Option<(bool, bool)> = overlay.hud.map(|hud| (hud.crosshair.is_some(), !hud.bars.is_empty()));

    assert_eq!(shown, expected, "{hidden:?}");
    assert!(overlay.window.is_some(), "a screen is no part of the HUD");
  }
}

#[test]
fn settling_keeps_a_screen_over_the_game_and_closes_it_under_the_menu() {
  let mut game: ScreensGame = ScreensGame::start();

  game.screens.open_inventory();
  game.screens.settle(false);

  assert!(game.screens.is_open());

  game.screens.settle(true);

  assert!(!game.screens.is_open());

  game.screens.settle(false);

  assert!(!game.screens.is_open(), "the menu closed does not bring it back");
}

#[test]
fn a_search_stays_open_until_its_read_refuses_the_holder() {
  let mut game: ScreensGame = ScreensGame::start();
  let holder: ObjectId = game.holder;

  game.tell_search(player_id(), holder);
  game.screens.settle(false);

  assert!(game.screens.is_open(), "taken by the loop or not yet");

  game.wait_window();
  game.screens.settle(false);

  assert!(game.screens.is_open(), "within reach");

  let away: Vec3 = Vec3::X * (Inventory::SEARCH_REACH + 100.0);

  game
    .game_loop
    .send(GameCommand::World(GameWorldCommand::Pose(MovementCamera::looking_at(
      away,
      away + Vec3::Z,
    ))))
    .expect("the loop takes it");
  game.wait_closed();

  // A living stalker is refused from the first read on.
  game.tell_search(player_id(), ObjectId::of_index(0));
  game.wait_closed();
}

#[test]
fn a_click_is_asked_once_however_many_passes_its_build_runs() {
  let mut game: ScreensGame = ScreensGame::start();
  let holder: ObjectId = game.holder;

  game.tell_search(player_id(), holder);

  for (label, asked) in [
    (
      "Take all",
      GamePlayerAsk::Control(GameControl::Inventory(InventoryCommand::TakeAll {
        holder: holder.get_raw(),
      })),
    ),
    ("Close window", GamePlayerAsk::Close),
  ] {
    let mut overlay: GamePlayerOverlay = game.wait_window();

    assert_eq!(click(&mut overlay, label), 2, "the click's build ran again");
    assert_eq!(overlay.asked, [asked]);
  }
}

/// Clicks `overlay`'s button labelled `label`, the build that takes the click discarding its first pass, returning how
/// many passes it ran. Laid out over three builds first, as a new window is sized and then anchored.
fn click(overlay: &mut GamePlayerOverlay, label: &str) -> usize {
  let context: egui::Context = egui::Context::default();
  let mut run = |events: Vec<egui::Event>, is_again: bool| {
    let mut passes: usize = 0;
    let mut output: egui::FullOutput = context.run_ui(
      egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0))),
        events,
        ..egui::RawInput::default()
      },
      |ui| {
        passes += 1;
        overlay.show(ui, OverlayCorners::default());

        if is_again && passes == 1 {
          ui.ctx().request_discard("a second pass");
        }
      },
    );

    // No renderer takes the font texture here.
    output.textures_delta.clear();

    (passes, output)
  };

  context.enable_accesskit();
  run(Vec::new(), false);
  run(Vec::new(), false);

  let (_, output) = run(Vec::new(), false);
  let bounds: egui::accesskit::Rect = output
    .platform_output
    .accesskit_update
    .expect("the tree")
    .nodes
    .iter()
    .find(|(_, node)| node.role() == egui::Role::Button && node.label() == Some(label))
    .and_then(|(_, node)| node.bounds())
    .expect("the button");
  let at: egui::Pos2 = egui::pos2(
    f64::midpoint(bounds.x0, bounds.x1) as f32,
    f64::midpoint(bounds.y0, bounds.y1) as f32,
  );
  let button = |pressed: bool| egui::Event::PointerButton {
    pos: at,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::default(),
  };

  run(vec![egui::Event::PointerMoved(at)], false);
  run(vec![button(true)], false);

  run(vec![button(false)], true).0
}
