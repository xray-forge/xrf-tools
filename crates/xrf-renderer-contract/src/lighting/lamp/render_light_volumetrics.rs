/// Shafts a shadowed light scatters in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderLightVolumetrics {
  /// Whether the light has shafts of its own, rather than only in a view that gives them to every shadowed light
  /// (`RenderLightShafts::Shadowed`).
  pub is_enabled: bool,
  /// Share of its light that the air scatters along the whole width of its reach.
  pub intensity: f32,
  /// Distance from the eye at which the shafts start to fade, in metres.
  pub fade_start: f32,
  /// Share of the shafts lost a metre past `fade_start`; zero for shafts that never fade.
  pub fade_rate: f32,
}
