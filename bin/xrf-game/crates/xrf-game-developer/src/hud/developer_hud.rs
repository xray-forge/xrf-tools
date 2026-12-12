use crate::hud::developer_crosshair::DeveloperCrosshair;
use crate::hud::developer_hud_bar::DeveloperHudBar;

/// The player's heads-up display over the view: a `crosshair` at its centre, `readout` lines bottom right above the
/// camera readout, such as the drawn weapon's rounds, and condition `bars` bottom left under the lasting `effects`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperHud {
  /// `None` hides it, as aiming down the sights does.
  pub crosshair: Option<DeveloperCrosshair>,
  pub readout: Vec<String>,
  pub bars: Vec<DeveloperHudBar>,
  /// One line a lasting effect, with its time left.
  pub effects: Vec<String>,
}
