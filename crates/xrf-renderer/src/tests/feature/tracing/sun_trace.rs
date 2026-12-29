use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderViewOptions;

use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::tracing::sun_trace::sun_trace_feature::SunTraceFeature;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

// At night between sun and moon the sun adds no light for a shadow to remove.
#[test]
fn traces_the_sun_only_while_it_has_a_colour() {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.mode.is_wireframe = false;

  let resolve: ResolveDecisions = ResolveDecisions {
    noise_frame: 0,
    reference_sample: None,
    is_temporal: true,
    is_ray_reconstructed: true,
  };
  let lighting = |sun: Vec4| LightingUniform {
    sun,
    ..bytemuck::Zeroable::zeroed()
  };

  assert!(SunTraceFeature::is_asked(
    &options,
    &lighting(Vec4::new(1.0, 0.9, 0.8, 1.0)),
    resolve
  ));
  assert!(!SunTraceFeature::is_asked(
    &options,
    &lighting(Vec4::new(0.0, 0.0, 0.0, 1.0)),
    resolve
  ));
}
