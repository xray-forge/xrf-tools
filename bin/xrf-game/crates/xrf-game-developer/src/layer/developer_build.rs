use crate::hud::developer_hud::DeveloperHud;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;
use crate::main_menu::developer_main_menu::DeveloperMainMenu;
use crate::menu_bar::developer_menu_bar::DeveloperMenuBar;
use crate::panel::developer_panel::DeveloperPanel;

/// Inputs of one developer layer build over `view`: `frame` lines top left, `camera` lines bottom right, open `panels`
/// as windows or a `loading` view over everything, the `menu_bar` in tools mode, the `main_menu` while it shows, an
/// optional `notice` beside the frame readout, the paused banner while `is_paused`, and the player's `hud` under
/// everything.
pub struct DeveloperBuild<'a> {
  pub view: DeveloperView,
  pub frame: &'a [String],
  pub camera: &'a [String],
  pub loading: Option<&'a DeveloperLoading>,
  /// Open panel views lent for the build; the game owns and fills each.
  pub panels: Vec<&'a mut dyn DeveloperPanel>,
  /// Menu bar lent for the build; the game owns and fills it in tools mode.
  pub menu_bar: Option<&'a mut DeveloperMenuBar>,
  /// Main menu lent for the build while it shows; the game owns and fills it. Tools mode hides it.
  pub main_menu: Option<&'a mut DeveloperMainMenu>,
  /// Persistent game notice, such as window input being off; never a toast's answer.
  pub notice: Option<&'a str>,
  /// Whether the game stands paused, which a banner at the screen's centre says; never shown over a load.
  pub is_paused: bool,
  /// Player's heads-up display; never shown over a load.
  pub hud: Option<&'a DeveloperHud>,
}

impl DeveloperBuild<'_> {
  /// Creates a bare build over `view`: no readouts, panels, menus, loading, notice, pause or HUD.
  pub fn over(view: DeveloperView) -> Self {
    Self {
      view,
      frame: &[],
      camera: &[],
      loading: None,
      panels: Vec::new(),
      menu_bar: None,
      main_menu: None,
      notice: None,
      is_paused: false,
      hud: None,
    }
  }
}
