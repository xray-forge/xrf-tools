use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  RenderAssetLighting, RenderColorSpace, RenderContactShadowMode, RenderDirectionalLight, RenderIndirectLightMode,
  RenderLightLevel, RenderLighting, RenderObjectCapture, RenderObjectLight, RenderObjectLook, RenderReflectionMode,
  RenderShowFlags, RenderSky, RenderViewFeatures, RenderViewOptions,
};

use crate::capture::object::object_shot::ObjectShot;

/// Texels across each shadow cascade of the key light.
const CASCADE_RESOLUTION: u32 = 4096;

/// Widths of the key light's cascades, in object radii.
///
/// A cascade of a perspective view is only sure to cover the first quarter of its width from the near plane. The last
/// one is therefore four times the object's depth, and the nearer one shades most of the object more finely.
const CASCADE_WIDTHS: [f32; 2] = [3.0, 8.0];

/// Options and lighting of an object's picture: its own look, without the viewport's options, level effects, or
/// anything that would change between pictures.
pub(crate) struct ObjectCaptureLook;

impl ObjectCaptureLook {
  /// Returns the options to draw `capture` with.
  pub(crate) fn create(capture: &RenderObjectCapture) -> RenderViewOptions {
    let look: &RenderObjectLook = &capture.look;
    let mut options: RenderViewOptions = RenderViewOptions::default();

    options.asset.lighting = Some(Self::get_rig(look));
    options.asset.backdrop = Some([0.0; 3]);

    let show: &mut RenderShowFlags = &mut options.show;

    show.is_sky_visible = false;
    show.is_clouded = false;
    show.is_fogged = false;
    show.is_lens_flared = false;
    show.is_sun_shafted = false;
    show.is_particled = false;

    let features: &mut RenderViewFeatures = &mut options.features;

    features.exposure.is_enabled = false;
    features.bloom.is_enabled = false;
    features.grass.is_enabled = false;
    features.water.is_enabled = false;
    features.reflections.mode = RenderReflectionMode::CubeMap;
    features.is_occlusion_culled = false;

    // Draws the object at full detail however small its picture is.
    features.lod.is_impostors = false;
    features.lod.ssa_discard = 0.0;
    features.lod.ssa_glod_start = 1.0;
    features.lod.ssa_glod_end = 0.0;

    features.shadows.cascades = CASCADE_WIDTHS.map(|width| width * capture.radius).to_vec();
    features.shadows.resolution = CASCADE_RESOLUTION;
    features.shadows.is_staggered = false;
    features.shadows.contact.mode = RenderContactShadowMode::CascadesOnly;

    features.ambient_occlusion.radius = look.occlusion_radius;
    features.ambient_occlusion.strength = look.occlusion_strength;
    features.indirect_light.mode = if look.bounce > 0.0 {
      RenderIndirectLightMode::ScreenSpace
    } else {
      RenderIndirectLightMode::Ambient
    };
    features.indirect_light.intensity = look.bounce;

    features.color_space = look.color_space;
    features.light_level = match look.color_space {
      RenderColorSpace::Gamma => RenderLightLevel::Authored,
      RenderColorSpace::Linear => RenderLightLevel::Anchored,
    };
    features.display_transform = look.display_transform;
    features.grading.contrast = look.contrast;
    features.grading.saturation = look.saturation;

    options
  }

  /// Returns the options for showing the object live: those of its capture, with the backdrop of the viewport's
  /// `options`.
  pub(crate) fn create_live(capture: &RenderObjectCapture, options: &RenderViewOptions) -> RenderViewOptions {
    let mut live: RenderViewOptions = Self::create(capture);

    live.asset.object = Some(*capture);
    live.asset.backdrop = options.asset.backdrop;
    live.asset.backdrop_checkerboard = options.asset.backdrop_checkerboard;

    live
  }

  /// Returns the lighting of `capture`: its studio lights, turned with the viewer, over a uniform ambient without a
  /// sky.
  pub(crate) fn create_lighting(capture: &RenderObjectCapture) -> RenderLighting {
    let look: &RenderObjectLook = &capture.look;
    let studio: RenderLighting = RenderLighting::for_asset(&Self::get_rig(look));

    RenderLighting {
      sun_direction: ObjectShot::get_light_direction(capture, &look.key),
      directional_lights: [&look.fill, &look.rim]
        .into_iter()
        .filter(|light| light.intensity > 0.0)
        .map(|light: &RenderObjectLight| RenderDirectionalLight {
          direction: ObjectShot::get_light_direction(capture, light),
          color: Vec3::from(light.color) * light.intensity,
        })
        .collect(),
      studio: look.reflections,
      sky: RenderSky {
        textures: [None, None],
        environments: [None, None],
        ..studio.sky
      },
      ..studio
    }
  }

  /// Returns the key light and ambient as an asset viewer's rig, without the light's direction, which the shot sets.
  fn get_rig(look: &RenderObjectLook) -> RenderAssetLighting {
    RenderAssetLighting {
      sun_elevation: 0.0,
      sun_azimuth: 0.0,
      sun_intensity: look.key.intensity,
      sun_color: look.key.color,
      ambient_intensity: look.ambient_intensity,
      ambient_color: look.ambient_color,
    }
  }
}
