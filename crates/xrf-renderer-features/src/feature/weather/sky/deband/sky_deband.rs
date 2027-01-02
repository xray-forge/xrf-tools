use xrf_renderer_contract::{RenderSky, RenderSkyKind, RenderViewOptions};
use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture};
use xrf_renderer_scene::{WeatherTextureUpload, WeatherTextures};

use crate::feature::view::level_passes::LevelPasses;
use crate::feature::weather::sky::deband::sky_deband_copies::SkyDebandCopies;
use crate::feature::weather::sky::deband::sky_deband_cube_parameters::SkyDebandCubeParameters;
use crate::feature::weather::sky::deband::sky_deband_flat_parameters::SkyDebandFlatParameters;
use crate::feature::weather::sky::deband::sky_deband_pass::SkyDebandPass;
use crate::feature::weather::sky::sky_parameters::SkyParameters;

/// Float copies of both keyframes' sky cubes and clouds, smoothed where their stored steps band
/// (`common/sky_deband.wgsl`).
///
/// Only the combine reads the copies. Other readers take the original textures.
pub(crate) struct SkyDeband {
  cubes: SkyDebandCopies,
  clouds: SkyDebandCopies,
}

impl SkyDeband {
  /// Pass names per keyframe.
  const CUBE_PASSES: [&'static str; 2] = ["sky deband cube 0", "sky deband cube 1"];
  const CLOUD_PASSES: [&'static str; 2] = ["sky deband clouds 0", "sky deband clouds 1"];

  /// Returns the sky's copies, none made yet.
  pub(crate) fn new() -> Self {
    Self {
      cubes: SkyDebandCopies::new(wgpu::TextureViewDimension::Cube),
      clouds: SkyDebandCopies::new(wgpu::TextureViewDimension::D2),
    }
  }

  /// Returns whether the view debands its sky: the smoothed debanding is on, and the sky is shown, lit and solid.
  pub(crate) fn is_asked(options: &RenderViewOptions) -> bool {
    let is_shown: bool = options.mode.is_lit && !options.mode.is_wireframe && options.show.is_sky_visible;

    is_shown && options.features.debanding.is_drawn()
  }

  /// Prepares the copies of this frame's `sky`: of its cubes, and of its clouds unless `options` hide them.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    textures: WeatherTextures<'_>,
    sky: &RenderSky,
    options: &RenderViewOptions,
  ) {
    let RenderSkyKind::Cubes(pictures) = &sky.kind;
    let get_upload = |reference: &Option<String>| -> Option<WeatherTextureUpload> {
      reference
        .as_deref()
        .and_then(|reference| textures.get_upload(reference))
    };
    let cubes: [Option<WeatherTextureUpload>; 2] = pictures.textures.each_ref().map(get_upload);
    let clouds: [Option<WeatherTextureUpload>; 2] = sky
      .clouds
      .textures
      .each_ref()
      .map(|reference| get_upload(reference).filter(|_| options.show.is_clouded));

    self.cubes.prepare(device, cubes);
    self.clouds.prepare(device, clouds);
  }

  /// Marks the copies of an unsubmitted frame as not filled, so the next frame smooths them again.
  pub(crate) fn abandon_frame(&mut self) {
    self.cubes.abandon_frame();
    self.clouds.abandon_frame();
  }

  /// Adds the smoothing passes due this frame and returns `sky` with the copies in place of their textures.
  pub(crate) fn add_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    passes: LevelPasses<'a>,
    sky: SkyParameters<'a>,
  ) -> SkyParameters<'a> {
    let pass: &SkyDebandPass = &passes.weather.sky_deband;
    let mut cubes: [GraphTexture; 2] = [sky.sky_cube_0, sky.sky_cube_1];
    let mut clouds: [GraphTexture; 2] = [sky.sky_clouds_0, sky.sky_clouds_1];

    for ((copy, drawn), label) in self
      .cubes
      .list_drawn()
      .into_iter()
      .zip(&mut cubes)
      .zip(Self::CUBE_PASSES)
    {
      let Some(copy) = copy else {
        continue;
      };
      let copied: GraphTexture = bindings.import_view(&mut *graph, "sky debanded", &copy.sampled);
      let source: GraphTexture = std::mem::replace(drawn, copied);

      if !copy.is_due {
        continue;
      }

      let parameters: SkyDebandCubeParameters<'_> = SkyDebandCubeParameters {
        cube: source,
        cube_sampler: sky.sky_clamp,
        faces: bindings.import_view(&mut *graph, "sky debanding", &copy.written),
      };
      let size: (u32, u32) = copy.size;

      graph
        .add_compute_pass(label)
        .parameters(&parameters)
        .record(move |context| pass.record_cube(context, size.0, &parameters));
    }

    for ((copy, drawn), label) in self
      .clouds
      .list_drawn()
      .into_iter()
      .zip(&mut clouds)
      .zip(Self::CLOUD_PASSES)
    {
      let Some(copy) = copy else {
        continue;
      };
      let copied: GraphTexture = bindings.import_view(&mut *graph, "sky debanded", &copy.sampled);
      let source: GraphTexture = std::mem::replace(drawn, copied);

      if !copy.is_due {
        continue;
      }

      let parameters: SkyDebandFlatParameters<'_> = SkyDebandFlatParameters {
        clouds: source,
        clouds_sampler: sky.sky_repeat,
        smoothed: bindings.import_view(&mut *graph, "sky debanding", &copy.written),
      };
      let size: (u32, u32) = copy.size;

      graph
        .add_compute_pass(label)
        .parameters(&parameters)
        .record(move |context| pass.record_flat(context, size, &parameters));
    }

    let ([sky_cube_0, sky_cube_1], [sky_clouds_0, sky_clouds_1]) = (cubes, clouds);

    SkyParameters {
      sky_cube_0,
      sky_cube_1,
      sky_clouds_0,
      sky_clouds_1,
      ..sky
    }
  }
}
