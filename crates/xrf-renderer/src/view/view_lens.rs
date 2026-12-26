use std::borrow::Cow;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  CameraView, RenderAntialiasing, RenderContactShadowMode, RenderReflectionMode, RenderScale, RenderShowFlags,
  RenderViewFeatures, RenderViewOptions, RenderVolumetricMode,
};

/// Adapts a view's options to its lens by turning off what the lens cannot draw correctly.
///
/// A perspective draws everything. Parallel rays, as in a level map or an editor's side view, have no eye point, so
/// effects that march or look up along the view, measure from the eye or model the lens are turned off: screen-space
/// and traced reflections, froxels and shafts, contact shadows, sky directions, the lens flare, the occlusion pyramid,
/// impostors and the upscalers. Their sun has one cascade over the visible box, and their grass is planted out to its
/// corners.
pub(crate) struct ViewLens;

impl ViewLens {
  /// Returns `options` adapted to `view`'s lens, unchanged for a perspective.
  pub(crate) fn fit<'a>(options: &'a RenderViewOptions, view: &CameraView) -> Cow<'a, RenderViewOptions> {
    match view.get_orthographic_extent() {
      Some(extent) => Cow::Owned(Self::fit_parallel(options.clone(), extent)),
      None => Cow::Borrowed(options),
    }
  }

  /// Returns `options` adapted to parallel rays that see a box of size `extent`: width, height and depth.
  fn fit_parallel(mut options: RenderViewOptions, extent: Vec3) -> RenderViewOptions {
    let show: &mut RenderShowFlags = &mut options.show;

    show.is_sky_visible = false;
    show.is_clouded = false;
    show.is_sky_hazed = false;
    show.is_lens_flared = false;
    show.is_sun_shafted = false;

    let features: &mut RenderViewFeatures = &mut options.features;

    features.reflections.mode = RenderReflectionMode::CubeMap;
    features.reflections.is_traced = false;
    features.reflections.is_water_reflected = false;
    features.volumetric.mode = RenderVolumetricMode::Shafts;
    features.lights.is_volumetric = false;
    features.shadows.contact.mode = RenderContactShadowMode::CascadesOnly;
    features.lod.is_impostors = false;
    features.is_occlusion_culled = false;
    // One cascade as wide as the box's diagonal holds the whole box for any light direction.
    features.shadows.cascades = vec![extent.length()];
    features.shadows.is_staggered = false;
    // The grass reaches the box's corners, within its largest radius.
    features.grass.radius = (extent.x.hypot(extent.y) * 0.5).ceil();

    // The upscalers need a perspective, so only temporal antialiasing remains.
    if matches!(
      features.antialiasing,
      RenderAntialiasing::Fsr | RenderAntialiasing::Dlss
    ) {
      features.antialiasing = RenderAntialiasing::Taa;
    }

    options.output.upscaling.scale = RenderScale::Native;
    options.output.upscaling.is_ray_reconstructed = false;

    options
  }
}
