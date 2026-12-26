use crate::hud::ui_crosshair::UiCrosshair;
use crate::hud::ui_hud_bar::UiHudBar;

/// Player's heads-up display over the view.
///
/// The `crosshair` is at the centre and the `quick` slots at the bottom centre. The `readout` lines, such as the drawn
/// weapon's rounds, are at the bottom right, and the condition `bars` at the bottom left under the lasting `effects`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiHud {
  /// Crosshair, or `None` to hide it, as when aiming down the sights.
  pub crosshair: Option<UiCrosshair>,
  pub readout: Vec<String>,
  pub bars: Vec<UiHudBar>,
  /// One line for each lasting effect, with its time left.
  pub effects: Vec<String>,
  /// One cell for each quick slot, in slot order.
  pub quick: Vec<String>,
}
