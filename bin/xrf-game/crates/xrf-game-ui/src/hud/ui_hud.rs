use crate::hud::ui_crosshair::UiCrosshair;
use crate::hud::ui_hud_bar::UiHudBar;

/// The player's heads-up display over the view: a `crosshair` at its centre, `readout` lines bottom right above what its
/// host keeps there, such as the drawn weapon's rounds, and condition `bars` bottom left under the lasting `effects`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiHud {
  /// `None` hides it, as aiming down the sights does.
  pub crosshair: Option<UiCrosshair>,
  pub readout: Vec<String>,
  pub bars: Vec<UiHudBar>,
  /// One line a lasting effect, with its time left.
  pub effects: Vec<String>,
}
