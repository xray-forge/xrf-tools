/// Layout of a top-down map of the level around the camera.
///
/// `width` is in metres and `resolution` in texels across. The map is seen from `height` metres above the camera,
/// reaches `depth` metres down, and moves by `step` metres. The view's shadow cull culls it, so its own passes do not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TopDownShape {
  pub label: &'static str,
  pub draw_pass: &'static str,
  /// Timer names of every pass a draw of it runs, which the frame's scheduler measures its cost by.
  pub passes: &'static [&'static str],
  /// Timer names of every pass a shifted draw runs: its copy, its shift with the strips, and what follows a draw.
  pub shift_passes: &'static [&'static str],
  /// Cost of one drawn texel in milliseconds, before the timer has measured one.
  pub seed: f32,
  pub width: f32,
  pub resolution: u32,
  pub height: f32,
  pub depth: f32,
  pub step: f32,
  /// Step of the height it is seen from, in metres.
  pub height_step: f32,
  /// Least frames between draws when only the scene's contents changed, so a streaming level redraws it no more often.
  pub content_delay: u32,
  pub is_tree_drawn: bool,
  /// Whether it holds the level's water alone.
  pub is_water: bool,
}

impl TopDownShape {
  /// Cover over the rain, trees included, since their leaves shelter.
  ///
  /// It is 64 m wide at 3 cm a texel for the rain streaks and the engine's wetting. `TopDownMap::fit_width` widens it
  /// to the wet reach for the traced reflections, 28 cm a texel at the default 250 m. Its step is always 64 texels, so
  /// a thin edge never shifts in it.
  pub(crate) const RAIN_SHADOW_MAP: Self = Self {
    label: "rain shadow map",
    draw_pass: "rain shadow map",
    passes: &["rain shadow map", "rain shadow map pyramid"],
    shift_passes: &[
      "rain shadow map copy",
      "rain shadow map shifted",
      "rain shadow map pyramid",
    ],
    seed: 7.0e-8,
    width: 64.0,
    resolution: 2048,
    height: 200.0,
    depth: 400.0,
    step: 2.0,
    height_step: 128.0,
    content_delay: 30,
    is_tree_drawn: true,
    is_water: false,
  };

  /// The level's own surface, which puddles are placed on, half a metre a texel.
  ///
  /// It reaches past the farthest puddles, so its edge never shows, and steps by 64 texels, so the static level never
  /// shifts in it. Trees that sway are left out, so the ground under their crowns is kept.
  pub(crate) const LEVEL_SURFACE: Self = Self {
    label: "level surface",
    draw_pass: "level surface",
    passes: &["level surface"],
    shift_passes: &["level surface copy", "level surface shifted"],
    seed: 7.0e-8,
    width: 1024.0,
    resolution: 2048,
    height: 200.0,
    depth: 400.0,
    step: 32.0,
    height_step: 128.0,
    content_delay: 30,
    is_tree_drawn: false,
    is_water: false,
  };

  /// The level's water around the camera, laid out as the level's surface, which puddles stay above and away from.
  pub(crate) const LEVEL_WATER: Self = Self {
    label: "level water",
    draw_pass: "level water",
    passes: &["level water"],
    shift_passes: &["level water copy", "level water shifted"],
    is_water: true,
    ..Self::LEVEL_SURFACE
  };
}
