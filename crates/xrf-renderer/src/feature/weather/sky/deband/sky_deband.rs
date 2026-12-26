use xrf_renderer_contract::{RenderSky, RenderViewOptions};
use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture};

use crate::feature::weather::sky::deband::sky_deband_cube_parameters::SkyDebandCubeParameters;
use crate::feature::weather::sky::deband::sky_deband_flat_parameters::SkyDebandFlatParameters;
use crate::feature::weather::sky::deband::sky_deband_pass::SkyDebandPass;
use crate::feature::weather::sky::deband::sky_deband_slot::SkyDebandSlot;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::pass::level_passes::LevelPasses;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;
use crate::scene::texture::weather_textures::WeatherTextures;

/// Float copies of both keyframes' sky cubes and clouds, smoothed where their stored steps band
/// (`common/sky_deband.wgsl`).
///
/// Only the combine reads the copies. Other readers take the original textures.
#[derive(Default)]
pub(crate) struct SkyDeband {
  /// Copies per keyframe; none for a texture that is not loaded or not drawn.
  cubes: [Option<SkyDebandSlot>; 2],
  clouds: [Option<SkyDebandSlot>; 2],
}

impl SkyDeband {
  /// Pass names per keyframe.
  const CUBE_PASSES: [&'static str; 2] = ["sky deband cube 0", "sky deband cube 1"];
  const CLOUD_PASSES: [&'static str; 2] = ["sky deband clouds 0", "sky deband clouds 1"];

  /// Returns whether the view debands its sky: the smoothed debanding is on, and the sky is shown, lit and solid.
  pub(crate) fn is_asked(options: &RenderViewOptions) -> bool {
    let is_shown: bool = options.mode.is_lit && !options.mode.is_wireframe && options.show.is_sky_visible;

    is_shown && options.features.debanding.is_drawn()
  }

  /// Prepares the copies of this frame's `sky`.
  ///
  /// A texture is copied again when it is loaded, replaced or uploaded anew. A texture that is not loaded, and clouds
  /// that `options` hide, keep no copy.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    textures: WeatherTextures<'_>,
    sky: &RenderSky,
    options: &RenderViewOptions,
  ) {
    let cubes: [Option<&str>; 2] = sky.textures.each_ref().map(Option::as_deref);
    let clouds: [Option<&str>; 2] = sky
      .clouds
      .textures
      .each_ref()
      .map(|texture| texture.as_deref().filter(|_| options.show.is_clouded));

    for (slots, references, dimension) in [
      (&mut self.cubes, cubes, wgpu::TextureViewDimension::Cube),
      (&mut self.clouds, clouds, wgpu::TextureViewDimension::D2),
    ] {
      for (slot, reference) in slots.iter_mut().zip(references) {
        let up: Option<(&str, WeatherTextureUpload)> =
          reference.and_then(|reference| textures.get_upload(reference).map(|upload| (reference, upload)));

        match (slot.as_mut(), up) {
          (_, None) => *slot = None,
          (Some(kept), Some((reference, upload))) if kept.reference == reference && kept.upload == upload => {
            kept.is_due = !kept.is_filled;
            kept.is_filled = true;
          }
          (_, Some((reference, upload))) => *slot = Some(SkyDebandSlot::new(device, reference, upload, dimension)),
        }
      }
    }
  }

  /// Marks the copies of an unsubmitted frame as not filled, so the next frame smooths them again.
  pub(crate) fn abandon_frame(&mut self) {
    for slot in self
      .cubes
      .iter_mut()
      .chain(&mut self.clouds)
      .flatten()
      .filter(|slot| slot.is_due)
    {
      slot.is_filled = false;
    }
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

    for ((slot, drawn), label) in self.cubes.iter().zip(&mut cubes).zip(Self::CUBE_PASSES) {
      let Some(slot) = slot else {
        continue;
      };
      let copied: GraphTexture = bindings.import_view(&mut *graph, "sky debanded", &slot.sampled);
      let source: GraphTexture = std::mem::replace(drawn, copied);

      if !slot.is_due {
        continue;
      }

      let parameters: SkyDebandCubeParameters<'_> = SkyDebandCubeParameters {
        cube: source,
        cube_sampler: sky.sky_clamp,
        faces: bindings.import_view(&mut *graph, "sky debanding", &slot.written),
      };
      let size: (u32, u32) = slot.upload.size;

      graph
        .add_compute_pass(label)
        .parameters(&parameters)
        .record(move |context| pass.record_cube(context, size.0, &parameters));
    }

    for ((slot, drawn), label) in self.clouds.iter().zip(&mut clouds).zip(Self::CLOUD_PASSES) {
      let Some(slot) = slot else {
        continue;
      };
      let copied: GraphTexture = bindings.import_view(&mut *graph, "sky debanded", &slot.sampled);
      let source: GraphTexture = std::mem::replace(drawn, copied);

      if !slot.is_due {
        continue;
      }

      let parameters: SkyDebandFlatParameters<'_> = SkyDebandFlatParameters {
        clouds: source,
        clouds_sampler: sky.sky_repeat,
        smoothed: bindings.import_view(&mut *graph, "sky debanding", &slot.written),
      };
      let size: (u32, u32) = slot.upload.size;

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
