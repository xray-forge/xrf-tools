/// The point a cycle is mixed at: a time of day, and a view position that modifiers may reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherMixPoint {
  /// Seconds, wrapped into the day.
  pub time: f32,
  /// View position, in engine space.
  pub view: [f32; 3],
}
