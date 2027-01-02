use xrf_renderer_contract::{CameraView, RenderFoliageSway, RenderGrassBender};
use xrf_renderer_scene::ViewTime;

use crate::feature::scene::grass::slots::grass_slot_value::GrassSlotValue;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;

/// Per-frame inputs of a view's grass beside its settings.
#[derive(Clone, Copy)]
pub struct GrassViewFrame<'a> {
  pub camera: &'a CameraView,
  /// Discard threshold, as the static cull compares it.
  pub discard_below: f32,
  /// Level's clock as the view reads it, which drives the wind.
  pub time: ViewTime,
  /// Sways that the tufts take, each one of the two, or `None` while the grass stands still.
  pub sways: Option<[RenderFoliageSway; 2]>,
  pub foliage: &'a FoliageWindValues,
  /// Puddle sites, where no tuft is planted, and the window they cover.
  pub puddles: (&'a wgpu::TextureView, GrassPuddlesUniform),
  /// Whether the view traces its light, and with it the cards' shadows.
  pub is_traced: bool,
  /// Whether the view's water traces every pixel's reflected ray this frame, which meets the cards whether or not they
  /// cast shadows.
  pub is_reflected: bool,
  /// Whether the settings ask the water to trace every pixel, even while no water shows. Cards used by nothing else are
  /// kept meanwhile.
  pub is_reflection_asked: bool,
  /// Reach of the sun's cascades where they draw the cards, else `None`.
  pub cascade_reach: Option<f32>,
  /// Slot light value the debug view shows over the ground, if any.
  pub slot_value: Option<GrassSlotValue>,
  /// Benders of the grass besides the view's camera.
  pub benders: &'a [RenderGrassBender],
}
