// A photographer's studio for an object to reflect: soft light panels fixed about the viewer, which stay in place on
// the picture as the object turns. Directions are in view space: `x` to the picture's right, `y` up, `z` towards the
// viewer.

// Flat panel of light: the directions to its middle and across it, half its width and height at a distance of one, and
// its radiance at a strength of one.
struct StudioPanel {
  middle: vec3<f32>,
  across: vec3<f32>,
  half_size: vec2<f32>,
  radiance: f32,
};

// A wide panel overhead leaning towards the viewer, for the long highlight along a barrel; a tall one to the left, on
// the key light's side; and a narrow, dimmer one behind the right, which picks out that edge.
const STUDIO_PANELS: array<StudioPanel, 3> = array<StudioPanel, 3>(
  StudioPanel(vec3<f32>(0.0, 0.8944, 0.4472), vec3<f32>(1.0, 0.0, 0.0), vec2<f32>(1.6, 0.5), 5.0),
  StudioPanel(vec3<f32>(-0.8944, 0.0, 0.4472), vec3<f32>(0.0, 1.0, 0.0), vec2<f32>(1.2, 0.35), 3.5),
  StudioPanel(vec3<f32>(0.9806, 0.0, -0.1961), vec3<f32>(0.0, 1.0, 0.0), vec2<f32>(1.2, 0.25), 2.5),
);
// Radiance of the rest of the studio, so nothing reflects plain black.
const STUDIO_WALLS: f32 = 0.3;

// Returns the share of a lobe `spread` wide about `at` that falls within `half_size` of zero, along one side of a
// panel. The argument of `tanh` is clamped where the result is already one, since some GPUs return NaN for large
// values.
fn studio_panel_share(at: f32, half_size: f32, spread: f32) -> f32 {
  let ends: vec2<f32> = tanh(clamp(vec2<f32>(at + half_size, at - half_size) / spread, vec2<f32>(-8.0), vec2<f32>(8.0)));

  return 0.5 * (ends.x - ends.y);
}

// Returns the light a surface of `roughness` reflects from the studio along `reflected`, at a strength of one.
fn studio_light(reflected: vec3<f32>, roughness: f32) -> f32 {
  let spread: f32 = max(roughness * roughness * 0.7, 0.04);
  var light: f32 = STUDIO_WALLS;

  for (var index: u32 = 0u; index < 3u; index++) {
    let panel: StudioPanel = STUDIO_PANELS[index];
    let facing: f32 = dot(reflected, panel.middle);

    if (facing <= 0.0) {
      continue;
    }

    let at: vec2<f32> = vec2<f32>(dot(reflected, panel.across), dot(reflected, cross(panel.middle, panel.across))) / facing;

    light += panel.radiance * studio_panel_share(at.x, panel.half_size.x, spread) *
      studio_panel_share(at.y, panel.half_size.y, spread);
  }

  return light;
}
