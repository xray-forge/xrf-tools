use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  RenderAssetLighting, RenderColorSpace, RenderContactShadowMode, RenderDirectionalLight, RenderIndirectLightMode,
  RenderLightLevel, RenderLighting, RenderObjectCapture, RenderObjectLight, RenderObjectLook, RenderReflectionMode,
  RenderShowFlags, RenderSky, RenderViewFeatures, RenderViewOptions,
};

use crate::capture::object::object_shot::ObjectShot;

/// Texels each of the key light's shadow cascades spans.
const CASCADE_RESOLUTION: u32 = 4096;

/// How wide the key light's cascades are, in the object's radii: a perspective's cascade surely holds no more than the
/// first quarter of its width from the near plane, so the last one is four times the object's depth, and a nearer one
/// shades most of it finer.
const CASCADE_WIDTHS: [f32; 2] = [3.0, 8.0];

/// What an object's picture is drawn with: its own look, over nothing of the viewport's, less all that stands about an
/// object in a level or drifts from one picture to the next.
pub(crate) struct ObjectCaptureLook;

impl ObjectCaptureLook {
  /// The options `capture` is drawn with.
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

    // An object is drawn whole however few pixels its picture has.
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

  /// The options a viewport shows `capture`'s object live with: the capture's, over the backdrop of the viewport's own
  /// `options`.
  pub(crate) fn create_live(capture: &RenderObjectCapture, options: &RenderViewOptions) -> RenderViewOptions {
    let mut live: RenderViewOptions = Self::create(capture);

    live.asset.object = Some(*capture);
    live.asset.backdrop = options.asset.backdrop;
    live.asset.backdrop_checkerboard = options.asset.backdrop_checkerboard;

    live
  }

  /// The lighting `capture` is drawn under: its studio's lights, turned with its viewer, over an ambient alike from
  /// every side, with no sky for it to take a shade from.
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

  /// The key light and the ambient as an asset viewer's rig; where the light stands is the shot's, not the rig's.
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
