use crate::camera::camera_view::CameraView;
use crate::feature::scene::grass::slots::grass_slot_value::GrassSlotValue;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::host::world::render_grass_bender::RenderGrassBender;
use crate::scene::level::view::view_time::ViewTime;

/// What a view's grass plants and draws by this frame beside its settings: the camera, the static cull's discard, the
/// wind, the puddles no tuft is planted in, how its cards cast shadows, and what bends it.
#[derive(Clone, Copy)]
pub(crate) struct GrassViewFrame<'a> {
  pub camera: &'a CameraView,
  /// `r_ssaDISCARD` as the static cull compares it.
  pub discard_below: f32,
  /// The level's clock as the view reads it, which the wind blows by.
  pub time: ViewTime,
  /// Whether the weather blows the wind at all.
  pub is_windy: bool,
  /// The wind's strength, `wind_strength_factor`.
  pub strength: f32,
  pub foliage: &'a FoliageWindValues,
  /// Where the puddles stood, and the window they stand in.
  pub puddles: (&'a wgpu::TextureView, GrassPuddlesUniform),
  /// Whether the view traces its light, which traces the cards' shadows.
  pub is_traced: bool,
  /// Whether the view's water traces every pixel's reflected ray, which meets the cards whether or not they shadow.
  pub is_reflected: bool,
  /// Whether the view's water is asked to trace every pixel's reflected ray but does not this frame, none of it showing
  /// lately: the cards keep the room tracing asked for, so water coming into sight meets them whole at once.
  pub is_reflection_held: bool,
  /// How far the sun's cascades reach where they draw the cards, none where they do not.
  pub cascade_reach: Option<f32>,
  /// The slots' light value the view's debug view shows over the ground, none where it shows none.
  pub slot_value: Option<GrassSlotValue>,
  /// What bends the grass besides the view's camera.
  pub benders: &'a [RenderGrassBender],
}
