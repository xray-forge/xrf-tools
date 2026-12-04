use crate::hud::developer_crosshair::DeveloperCrosshair;

/// The player's heads-up display over the view: a `crosshair` at its centre and `readout` lines bottom right, above
/// the camera readout, such as the drawn weapon's rounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperHud {
  /// `None` hides it, as aiming down the sights does.
  pub crosshair: Option<DeveloperCrosshair>,
  pub readout: Vec<String>,
}
