use std::collections::BTreeSet;

use xrf_game_developer::{DeveloperBar, DeveloperMenu, DeveloperMenuItem, DeveloperPanelKind};
use xrf_game_loop::LoopPace;

use crate::console::commands::game_camera_commands::GameCameraCommands;
use crate::console::commands::game_input_commands::GameInputCommands;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::state::game_pause_reason::GamePauseReason;
use crate::view::game_followed::GameFollowed;

/// The game's side of tools mode's bar: it owns the bar, fills its menus while tools mode is on, made again only once
/// the panels held open, the developer's pause, what the view follows or the window's input change, and hands each item
/// clicked over as the console line it shows, run as the tools' own. Its menus, left to right: General, saving the
/// settings, the window's input, marked while it plays, and quitting;
/// Panels, every panel, the open ones marked, a click opening one shut and shutting one open; Time, the developer's
/// pause, marked while it holds, and steps of 1, 10 and 100 ticks; and View, the free camera, marked while it flies.
#[derive(Debug, Default)]
pub(crate) struct GameBar {
  bar: DeveloperBar,
  /// The panels held open when its menus were last made, none before the first fill.
  shown: Option<BTreeSet<DeveloperPanelKind>>,
  /// Whether the developer's pause held the game when its menus were last made.
  is_paused_shown: bool,
  /// Whether the view followed the free camera when its menus were last made.
  is_free_shown: bool,
  /// Whether the window's input played when its menus were last made.
  is_window_input_shown: bool,
}

impl GameBar {
  /// The steps the Time menu offers, in ticks.
  const STEPS: [u64; 3] = [1, 10, 100];

  /// Fills the bar for `open`, the panels the game holds open, `pace`, how the running game's loop moves, none while no
  /// game runs, `followed`, what the view follows, and whether the window's input plays (`is_window_input`); made
  /// again only where any changed what it shows since the last fill.
  pub(crate) fn fill(
    &mut self,
    open: &BTreeSet<DeveloperPanelKind>,
    pace: Option<&LoopPace>,
    followed: &GameFollowed,
    is_window_input: bool,
  ) {
    let is_paused: bool = pace.is_some_and(|pace| pace.is_held_by(GamePauseReason::DEVELOPER));
    let is_free: bool = followed.get_flight().is_some();

    if self.shown.as_ref() == Some(open)
      && self.is_paused_shown == is_paused
      && self.is_free_shown == is_free
      && self.is_window_input_shown == is_window_input
    {
      return;
    }

    self.bar.set_menus(vec![
      Self::create_general_menu(is_window_input),
      Self::create_panels_menu(open),
      Self::create_time_menu(is_paused),
      Self::create_view_menu(is_free),
    ]);
    self.shown = Some(open.clone());
    self.is_paused_shown = is_paused;
    self.is_free_shown = is_free;
    self.is_window_input_shown = is_window_input;
  }

  /// The bar, lent to the layer's build.
  pub(crate) fn lend_bar(&mut self) -> &mut DeveloperBar {
    &mut self.bar
  }

  /// What the bar's items asked since the last take, each its console line.
  pub(crate) fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self.bar.take_asked().into_iter().map(GamePanelAsk::Console).collect()
  }

  /// Every panel, by its title, those in `open` marked.
  fn create_panels_menu(open: &BTreeSet<DeveloperPanelKind>) -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("Panels"),
      items: DeveloperPanelKind::ALL
        .into_iter()
        .map(|kind| {
          let is_open: bool = open.contains(&kind);
          let state: &str = if is_open { "off" } else { "on" };

          DeveloperMenuItem {
            is_checked: is_open,
            ..DeveloperMenuItem::new(kind.get_title(), format!("panel {} {state}", kind.get_name()))
          }
        })
        .collect(),
    }
  }

  /// Saving the settings as they stand; the window's input, marked while it plays (`is_window_input`), a click leaving
  /// only an agent's input playing then and giving the window its input back otherwise, though with it off no click of
  /// the window's reaches the bar; and quitting.
  fn create_general_menu(is_window_input: bool) -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("General"),
      items: vec![
        DeveloperMenuItem::new("Save settings", "save"),
        DeveloperMenuItem {
          is_checked: is_window_input,
          ..DeveloperMenuItem::new(
            "Window input",
            if is_window_input {
              GameInputCommands::OFF
            } else {
              GameInputCommands::ON
            },
          )
        },
        DeveloperMenuItem::new("Quit", "quit"),
      ],
    }
  }

  /// The developer's pause, marked while `is_paused`, a click letting it go then and holding the game otherwise; then
  /// each step, which pauses the game where it ends.
  fn create_time_menu(is_paused: bool) -> DeveloperMenu {
    let mut items: Vec<DeveloperMenuItem> = vec![DeveloperMenuItem {
      is_checked: is_paused,
      ..DeveloperMenuItem::new("Pause", if is_paused { "pause off" } else { "pause on" })
    }];

    items.extend(
      Self::STEPS
        .into_iter()
        .map(|ticks| DeveloperMenuItem::new(format!("Step {ticks}"), format!("step {ticks}"))),
    );

    DeveloperMenu {
      title: String::from("Time"),
      items,
    }
  }

  /// The free camera, marked while `is_free`, a click ending its flight then and starting one otherwise.
  fn create_view_menu(is_free: bool) -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("View"),
      items: vec![DeveloperMenuItem {
        is_checked: is_free,
        ..DeveloperMenuItem::new(
          "Free camera",
          if is_free {
            GameCameraCommands::LEAVE
          } else {
            GameCameraCommands::ENTER
          },
        )
      }],
    }
  }
}
