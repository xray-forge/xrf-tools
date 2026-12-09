/// Game clock as the host runs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostClock {
  /// Game seconds since midnight.
  pub time: f32,
  /// Game seconds per real second, nought while the host holds its day; paces weather effects and lens flare fades.
  pub rate: f32,
}
