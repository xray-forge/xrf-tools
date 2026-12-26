/// Game clock run by the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostClock {
  /// Game seconds since midnight.
  pub time: f32,
  /// Game seconds per real second, zero while the host holds the day; it paces weather effects and lens flare fades.
  pub rate: f32,
}
