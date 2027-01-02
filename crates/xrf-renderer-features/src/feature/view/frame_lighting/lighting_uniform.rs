use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  RenderAmbientOcclusionSettings, RenderFogSettings, RenderLightLevel, RenderLighting, RenderSkyKind,
  RenderSkyReflection, RenderViewOptions, get_light_specular,
};
use xrf_renderer_core::ShaderStruct;
use xrf_renderer_scene::{GpuTracing, anchored_light, authored_light};

use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::lighting::bitmask::bitmask_search::BitmaskSearch;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;

/// Lighting of one viewport, read by the shaders as `Lighting`. The sun is in that viewport's view space.
///
/// Linear lighting takes its levels from the sky as the frame draws it. The frame's first pass (`SkyIrradiance`)
/// projects the sky and writes this uniform again with those levels (`levelled_lighting` in `common/sky_level.wgsl`).
/// Fields marked "from the projected sky" are filled there; the CPU writes them as if there were no sky.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Lighting")]
pub struct LightingUniform {
  /// Direction to the sun, in view space.
  pub to_sun: Vec4,
  /// Sun colour, then its specular weight, at the pre-exposure. At the anchored levels it comes from the projected sky,
  /// anchored over the sky's light and the ambient; the CPU anchors it over the ambient alone.
  pub sun: Vec4,
  /// Ambient light, at the pre-exposure.
  pub ambient: Vec4,
  /// Colour of the sky's light times the lights' gain, then 1 at the anchored levels, where the sky's light is the
  /// square of display values.
  pub sky_light: Vec4,
  /// Fallback for the sky's irradiance, then 1 once both irradiance cubes are uploaded.
  pub sky_irradiance: Vec4,
  /// Sky irradiance over π as order-2 spherical harmonics in display-encoded units, from the projected sky. It is the
  /// sky's light in linear lighting, and zero in gamma lighting.
  pub sky_harmonics: [Vec4; 9],
  /// Per-channel scale of the sky light reflections read, then the sky's share of the fog colour
  /// (`RenderFogSettings::sky_color`), from the projected sky.
  ///
  /// At the anchored levels the scale is the one that takes the harmonics to the anchored sky light, so a rough
  /// reflection of the sky agrees with its diffuse light. Elsewhere, or while the sky is too dark to have a shape, the
  /// scale is 1 and the share 0, which leaves the fog the weather's colour.
  pub sky_reflected: Vec4,
  /// Fog colour as the weather authors it, a display value that passes convert with `common/fog_colour`, then 1 where
  /// fog is drawn.
  pub fog_color: Vec4,
  /// Offset and slope of the fog, then 1 where far geometry fades into the sky's haze above the fold, then 1 where the
  /// sky is drawn.
  pub fog: Vec4,
  /// Multiplier of the sky's cubes, then the blend between the two.
  pub sky: Vec4,
  /// Rotations of the sky and of the clouds, the brightness of the sky's cubes, then 1 where they are shown through the
  /// tonemap.
  pub sky_params: Vec4,
  /// Drift of the two cloud layers over their textures, wrapped within the repeat (`SkyFeature::get_cloud_drift`): the
  /// first in `xy`, the second in `zw`.
  pub cloud_drift: Vec4,
  /// Cloud colour and cover; zero where clouds are hidden.
  pub clouds: Vec4,
  /// 1 where the rain's gloss weighs the sky's reflection (`RenderSkyReflection`), 1 where the specular is tinted, 1
  /// where refractive glass replaces the translucent surfaces, and 1 where lighting is linear (`RenderColorSpace`): the
  /// colours here are linear and the irradiance cubes are decoded when read.
  pub shading: Vec4,
  /// Pre-exposure per cd/m² (`PreExposure`) of this frame and of the last, which rescales a history, then the luminance
  /// of one display-encoded light unit in cd/m² (`LightUnits`) for the weather, from the projected sky at the physical
  /// levels, and for the local lights.
  ///
  /// `sun` and `ambient` already include the weather's unit and the pre-exposure; shaders apply both to the light they
  /// compute from authored values.
  pub pre_exposure: Vec4,
  /// Bounced light of the occlusion's creases (VBAO only), then 1 each where the scene is lit, the exposure adapts and
  /// the occlusion darkens.
  pub params: Vec4,
  /// Ambient, sky light and sun as a forward pass takes them: the weather's display values at the forward passes' own
  /// share (`FORWARD_AMBIENT`, `FORWARD_SKY_LIGHT`), not scaled by the look or decoded, since those passes output a
  /// display colour.
  pub forward_ambient: Vec4,
  pub forward_sky_light: Vec4,
  pub forward_sun: Vec4,
  /// Sun sprite colour times its fade, then half its side as a share of its distance; zero when none is drawn.
  pub sun_sprite: Vec4,
  /// Density of the sun's shafts, zero where they are not drawn, the density of the rain, then 1 where the fog fades
  /// particles and distortion; the rest is unused.
  pub weather: Vec4,
  /// 1 while flora is lit as foliage, the sunlight it transmits from behind, the share of the sun's colour that light
  /// keeps, and the share of the ambient occlusion plants take.
  pub flora: Vec4,
  /// 1 where indirect light is gathered and added.
  pub indirect: Vec4,
  /// 1 where reflections are traced and blended in, the frame pixels per traced pixel along each axis, their intensity,
  /// and the expansion of the sky's highlights as light (`sky_as_light`).
  pub reflections: Vec4,
  /// Height, density and sun colour of the height fog, then 1 where it is drawn; zero where only the distance fog is.
  pub height_fog: Vec4,
  /// Fog share past which the height fog fades surfaces into the sky behind them, then 1 where it does; zero where they
  /// fade by the square of the fog.
  pub sky_fade: Vec4,
  /// Roughness from which a traced reflection fades into the prefiltered sky, roughness past which a surface is not
  /// traced, then the brightness of the studio panels surfaces reflect (`common/studio`), zero for none, and the
  /// strength of the puddles' reflections, 1 where they reflect as water does.
  pub reflection_cut: Vec4,
  /// Share of the frame's exposure that the painted pictures (sky, clouds, fog colour) are shown at, then 1 where that
  /// is a share of the pre-exposure. The GPU sets the share at the anchored levels (`adapted_picture_share` in
  /// `common/sky_level.wgsl`) and at the physical levels (`PictureLaw`); at the authored levels it stays 1.
  pub pictures: Vec4,
  /// Gain of the lights (`LightUnits::light_gain`) at the authored levels, where their diffuse sum is decoded once
  /// (`authored_diffuse` in `common/image_based_lighting`), zero elsewhere, then the sun's display colour as the
  /// weather authors it, times the look's sun scale.
  ///
  /// The froxels scatter that colour as display values at the authored levels (`froxel_inject`), and forward passes
  /// take it at the anchored levels (`sun_shown`). It is zero elsewhere.
  pub summed_light: Vec4,
  /// Display parameters of the present pass (`DisplayMode::get_display`), inverted to place the painted pictures and a
  /// view's backdrop in the scene (`picture_for_display`, `scene_for_display` in `common/display_transform`).
  pub display: Vec4,
  /// World position of the eye, the origin of the height fog's ray (`fog_amount_at`); `w` is unused.
  pub eye: Vec4,
}

impl LightingUniform {
  /// Reflectivity setting at which a puddle reflects as water does, the default.
  const WATER_REFLECTIVITY: f32 = 0.4;
  /// Share of the ambient that forward passes take, which double the light they have summed.
  const FORWARD_AMBIENT: f32 = 0.5;
  /// Share of the sky's light that forward passes take: doubled with the rest, it is half the colour that the sky's
  /// irradiance weighs elsewhere.
  const FORWARD_SKY_LIGHT: f32 = 0.25;

  pub fn new(lighting: &RenderLighting, view: Mat4, options: &RenderViewOptions, frame: &LightingFrame) -> Self {
    // The light's travel direction, negated and taken into view space.
    let to_sun: Vec3 = view
      .transform_vector3(-lighting.get_sun_direction())
      .normalize_or_zero();
    let fog = lighting.fog.filter(|_| options.show.is_fogged);
    let (offset, scale) = fog.map_or((0.0, 0.0), |fog| fog.get_params());
    let flag = |is: bool| u32::from(is) as f32;
    let occlusion: &RenderAmbientOcclusionSettings = &options.features.ambient_occlusion;
    let height_fog: &RenderFogSettings = &options.features.fog;
    // Occlusion runs only where the view is lit and solid.
    let is_occluded: bool = occlusion.is_enabled && options.mode.is_lit && !options.mode.is_wireframe;
    // The weather's colours are display values. Where light is linear their hue is decoded and their strength kept, in
    // the weather's unit at the pre-exposure. The shaders decode the sky's, the clouds' and the sprite's colours with
    // their pictures, and the forward passes take colours as display values.
    let is_linear: bool = options.is_light_linear();
    let pre_exposure: PreExposure = frame.exposure.pre_exposure;
    let light_scale: f32 = frame.light_units.weather * pre_exposure.current;
    let gain: f32 = frame.light_units.light_gain;
    let light = |colour: Vec3| authored_light(colour, is_linear) * gain * light_scale;
    let level: Option<RenderLightLevel> = options.get_physical_light_level();
    let is_anchored: bool = level == Some(RenderLightLevel::Anchored);
    let scales = &options.features.light_scales;
    let ambient: Vec3 = lighting.get_ambient(scales);
    let sky_light: Vec3 = lighting.get_sky_light(scales);
    let RenderSkyKind::Cubes(cubes) = &lighting.sky.kind;

    // At the physical levels a white surface facing the sun shows its illuminance over π. At the anchored levels the
    // sun is anchored over the ambient and its specular follows it. Otherwise it is the weather's sun with its specular
    // weight, which the lighting adds to the diffuse in display values at the authored levels (`image_based_terms`).
    let sun: Vec4 = match frame.daylight {
      Some(daylight) => {
        let sun: Vec3 = daylight.sun / std::f32::consts::PI;

        (sun * pre_exposure.current).extend(get_light_specular(sun, true) * pre_exposure.current)
      }
      None if is_anchored => {
        let sun: Vec3 = anchored_light(lighting.get_sun_color(scales), ambient);

        (sun * light_scale).extend(get_light_specular(sun, true) * light_scale)
      }
      None => light(lighting.get_sun_color(scales)).extend(lighting.get_sun_specular(scales) * gain * light_scale),
    };

    Self {
      to_sun: to_sun.extend(0.0),
      sun,
      // The weather's flat ambient lifts its nights; the physical levels drop it for a real night's dark.
      ambient: match level {
        Some(RenderLightLevel::Physical) => Vec4::ZERO,
        Some(RenderLightLevel::Anchored) => (anchored_light(ambient, Vec3::ZERO) * light_scale).extend(0.0),
        Some(RenderLightLevel::Authored) | None => light(ambient).extend(0.0),
      },
      // `srgb_light` keeps the gain as a scale. The flag marks the sky light that is the square of display values,
      // which the anchored levels anchor.
      sky_light: (sky_light * gain).extend(flag(is_anchored)),
      sky_irradiance: lighting.sky_irradiance.extend(flag(frame.is_irradiance_up)),
      sky_harmonics: [Vec4::ZERO; 9],
      sky_reflected: Vec4::new(1.0, 1.0, 1.0, 0.0),
      fog_color: fog.map_or(Vec3::ZERO, |fog| fog.color).extend(flag(fog.is_some())),
      fog: Vec4::new(
        offset,
        scale,
        flag(options.show.is_sky_hazed),
        flag(options.show.is_sky_visible),
      ),
      sky: cubes.color.extend(frame.sky_blend),
      sky_params: Vec4::new(
        cubes.rotation,
        lighting.sky.clouds.rotation,
        cubes.brightness,
        flag(cubes.is_tonemapped),
      ),
      cloud_drift: frame.cloud_drift,
      clouds: if options.show.is_clouded {
        lighting.sky.clouds.color
      } else {
        Vec4::ZERO
      },
      shading: Vec4::new(
        flag(lighting.sky_reflection == RenderSkyReflection::RainGloss),
        flag(lighting.is_specular_tinted),
        flag(options.mode.is_lit && !options.mode.is_wireframe && options.features.glass.is_refractive()),
        flag(is_linear),
      ),
      pre_exposure: Vec4::new(
        pre_exposure.current,
        pre_exposure.previous,
        frame.light_units.weather,
        frame.light_units.local,
      ),
      params: Vec4::new(
        if is_occluded && !occlusion.is_gtao() {
          occlusion.vbao.bounce
        } else {
          0.0
        },
        flag(options.mode.is_lit),
        flag(frame.exposure.is_adapting),
        flag(is_occluded),
      ),
      forward_ambient: (lighting.ambient_color * Self::FORWARD_AMBIENT).extend(0.0),
      forward_sky_light: (lighting.sky_light_color * Self::FORWARD_SKY_LIGHT).extend(0.0),
      forward_sun: lighting.sun_color.extend(0.0),
      sun_sprite: frame.sun_sprite,
      weather: Vec4::new(
        if options.show.is_sun_shafted && options.mode.is_lit {
          lighting.get_sun_shafts(&options.features.sun_shafts)
        } else {
          0.0
        },
        lighting.rain.map_or(0.0, |rain| rain.density),
        flag(fog.is_some_and(|fog| fog.is_fading_particles)),
        0.0,
      ),
      flora: Vec4::new(
        flag(options.features.grass.foliage.is_flow_field()),
        options.features.grass.foliage.sss_intensity,
        options.features.grass.foliage.sss_color,
        occlusion.plant_strength,
      ),
      indirect: Vec4::new(
        // Whether the search gathers light does not depend on whether its occlusion is traced.
        flag(BitmaskSearch::new(options, GpuTracing::Unavailable).is_some_and(|search| search.is_lit)),
        0.0,
        0.0,
        0.0,
      ),
      reflections: ReflectionTrace::new(options).map_or(Vec4::ZERO, |trace| {
        Vec4::new(1.0, trace.get_ratio() as f32, trace.intensity, trace.sky_gain)
      }),
      height_fog: if fog.is_some() && options.mode.is_lit && height_fog.is_height_fog() {
        Vec4::new(height_fog.height, height_fog.density, height_fog.sun_color, 1.0)
      } else {
        Vec4::ZERO
      },
      sky_fade: if fog.is_some() && options.mode.is_lit && height_fog.is_height_fog() && height_fog.sky_fade > 0.0 {
        Vec4::new(height_fog.sky_fade, 0.0, 0.0, 1.0)
      } else {
        Vec4::ZERO
      },
      reflection_cut: {
        let limit: f32 = options.features.reflections.trace_roughness;

        Vec4::new(
          limit * (2.0 / 3.0),
          limit,
          lighting.studio,
          options.features.rain.reflectivity / Self::WATER_REFLECTIVITY,
        )
      },
      pictures: Vec4::new(1.0, flag(level == Some(RenderLightLevel::Physical)), 0.0, 0.0),
      summed_light: {
        let sun: Vec3 = lighting.get_sun_color(scales);

        match level {
          Some(RenderLightLevel::Authored) => Vec4::new(gain, sun.x, sun.y, sun.z),
          Some(RenderLightLevel::Anchored) => Vec4::new(0.0, sun.x, sun.y, sun.z),
          Some(RenderLightLevel::Physical) | None => Vec4::ZERO,
        }
      },
      display: frame.display,
      eye: view.inverse().w_axis.truncate().extend(0.0),
    }
  }

  /// Returns whether surfaces are shaded by the shared BRDF, as `is_brdf_shared` in `common/lighting` does: the
  /// coloured specular of the sun and the lamps then has a target of its own.
  pub fn is_brdf_shared(&self) -> bool {
    self.shading.w > 0.5 && self.summed_light.x <= 0.0
  }

  /// Returns whether the sun has a colour. A black sun, as at night between sun and moon, lights and shadows nothing.
  pub(crate) fn is_sunlit(&self) -> bool {
    self.sun.truncate() != Vec3::ZERO
  }
}
