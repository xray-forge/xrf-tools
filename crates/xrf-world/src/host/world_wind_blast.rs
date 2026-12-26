use std::time::Duration;

/// Wind blast brought by an ambient effect, `wind_blast_*`. The default, for an effect that writes none, has no
/// strength and blows straight ahead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldWindBlast {
  /// Wind strength at the peak of the blast, `wind_blast_strength`.
  pub strength: f32,
  /// Direction in radians about the vertical, `wind_blast_longitude`.
  pub longitude: f32,
  /// Rise time, `wind_blast_in_time`.
  pub in_time: Duration,
  /// Fall time after the effect ends, `wind_blast_out_time`.
  pub out_time: Duration,
}
