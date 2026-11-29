use std::collections::BTreeSet;

use xrf_game_developer::{DeveloperBar, DeveloperMenu, DeveloperMenuItem, DeveloperPanelKind};

use crate::developer::game_panel_ask::GamePanelAsk;

/// The game's side of the drawer's bar: it owns the bar, fills its menus while the drawer is open, made again only once
/// the panels held open change, and hands each item clicked over as the console line it shows, run as the drawer's
/// own. Its menus, left to right: General, saving the settings and quitting; and Panels, every panel, the open ones
/// marked, a click opening one shut and shutting one open.
#[derive(Debug, Default)]
pub(crate) struct GameBar {
  bar: DeveloperBar,
  /// The panels held open when its menus were last made, none before the first fill.
  shown: Option<BTreeSet<DeveloperPanelKind>>,
}

impl GameBar {
  /// Fills the bar for `open`, the panels the game holds open, where they changed since the last fill.
  pub(crate) fn fill(&mut self, open: &BTreeSet<DeveloperPanelKind>) {
    if self.shown.as_ref() == Some(open) {
      return;
    }

    self
      .bar
      .set_menus(vec![Self::create_general_menu(), Self::create_panels_menu(open)]);
    self.shown = Some(open.clone());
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

  /// Saving the settings as they stand, and quitting.
  fn create_general_menu() -> DeveloperMenu {
    DeveloperMenu {
      title: String::from("General"),
      items: vec![
        DeveloperMenuItem::new("Save settings", "save"),
        DeveloperMenuItem::new("Quit", "quit"),
      ],
    }
  }
}
