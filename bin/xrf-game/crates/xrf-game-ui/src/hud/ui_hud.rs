use crate::hud::ui_crosshair::UiCrosshair;
use crate::hud::ui_hud_bar::UiHudBar;

/// The player's heads-up display over the view: a `crosshair` at its centre, `readout` lines bottom right above what its
/// host keeps there, such as the drawn weapon's rounds, condition `bars` bottom left under the lasting `effects`, and
/// the `quick` slots in a row bottom centre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiHud {
  /// `None` hides it, as aiming down the sights does.
  pub crosshair: Option<UiCrosshair>,
  pub readout: Vec<String>,
  pub bars: Vec<UiHudBar>,
  /// One line a lasting effect, with its time left.
  pub effects: Vec<String>,
  /// One cell a quick slot naming a section, in slot order.
  pub quick: Vec<String>,
}
