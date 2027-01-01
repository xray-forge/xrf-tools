/// Tracing settings of the refractive water's reflection for this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WaterReflectionTrace {
  /// Distance in metres that screen misses are traced over; zero when they are not traced.
  pub distance: f32,
  /// Frames between two rays of a pixel.
  pub turns: u32,
  /// Frame count, which picks the pixels that trace.
  pub frame: u32,
  /// Factor on `turns` for a still, dim reflection, at least one.
  pub dim_turns: u32,
  /// Steps of the screen march, at least one.
  pub march_steps: u32,
  /// Whether every pixel traces every frame, with the screen resolving only plants beyond the grass cards
  /// (`RenderReflectionSettings::is_water_fully_traced`).
  pub is_full: bool,
}
