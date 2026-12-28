use xray_level::{BuildPrjFile, LevelDynamicLight, LevelLight, LevelLightsChunk, LevelLightsFile};
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{HeadingPitch, Sky, SkyLight};
use xrf_math::{Color, Vector3d};

use crate::light::bake::light_quality::LightQuality;

/// Creates `build.lights` from the light layers of `build.prj`.
pub(crate) struct LightLayers;

impl LightLayers {
  /// Creates `build.lights` as xrLC does (`Build.cpp`, `Build_Load.cpp`): the `$static`, `$hemi` and `$sun` layers
  /// become chunks 0, 1 and 2.
  ///
  /// The sun is regenerated when `quality` asks for its own ([`Self::get_sun_layer`]).
  ///
  /// # Errors
  ///
  /// Returns an error for a layer that is missing or empty, or a sun the sky cannot place.
  pub(crate) fn build(project: &BuildPrjFile, quality: LightQuality) -> XrfResult<LevelLightsFile> {
    let control = |name: &str| -> XrfResult<u32> {
      project
        .light_controls
        .iter()
        .position(|control| control.name.value.eq_ignore_ascii_case(name))
        .and_then(|control| u32::try_from(control).ok())
        .ok_or_else(|| XrfError::invalid(format!("build.prj has no {name} light layer")))
    };
    let layer = |name: &str, control: u32| -> XrfResult<Vec<LevelDynamicLight>> {
      let lights: Vec<LevelDynamicLight> = project
        .static_lights
        .iter()
        .filter(|light| light.controller == control)
        .cloned()
        .collect();

      if lights.is_empty() {
        return Err(XrfError::invalid(format!(
          "build.prj's {name} light layer holds no light"
        )));
      }

      Ok(lights)
    };
    let static_lights: Vec<LevelDynamicLight> = layer("$static", control("$static")?)?;
    let hemi: Vec<LevelDynamicLight> = layer("$hemi", control("$hemi")?)?;
    let sun_control: u32 = control("$sun")?;
    let mut sun: Vec<LevelDynamicLight> = layer("$sun", sun_control)?;

    if let Some(sun_quality) = quality.get_sun_quality() {
      let angles: HeadingPitch = HeadingPitch::of_direction(&Self::get_sun_direction(project, sun_control, &sun));

      sun = Self::get_sun_layer(sun, sun_control, Sky::get_sun(sun_quality, &angles)?);
    }

    let chunk = |id: u32, lights: &[LevelDynamicLight]| LevelLightsChunk::Lights {
      id,
      lights: lights.iter().map(Self::get_light).collect(),
    };

    Ok(LevelLightsFile {
      chunks: vec![chunk(0, &static_lights), chunk(1, &hemi), chunk(2, &sun)],
    })
  }

  /// Returns the sun layer with its directional lights replaced by `generated`, or `held` when their number already
  /// matches.
  ///
  /// The editor generates the layer's directional lights and adds the scene's own as point lights (`LevelBuildLights`),
  /// so the point lights are kept.
  fn get_sun_layer(held: Vec<LevelDynamicLight>, controller: u32, generated: Vec<SkyLight>) -> Vec<LevelDynamicLight> {
    if held.iter().filter(|light| light.is_sun()).count() == generated.len() {
      return held;
    }

    generated
      .iter()
      .map(|light| {
        LevelDynamicLight::new_directional(
          controller,
          Color::new(light.energy, light.energy, light.energy, 1.0),
          light.direction,
        )
      })
      .chain(held.into_iter().filter(|light| !light.is_sun()))
      .collect()
  }

  /// Returns the direction the sun's light travels.
  ///
  /// It is the directional dynamic light the editor writes under `$sun`, or the mean of the layer's directional
  /// `lights`, which spread three degrees around it.
  fn get_sun_direction(project: &BuildPrjFile, control: u32, lights: &[LevelDynamicLight]) -> Vector3d {
    if let Some(sun) = project
      .dynamic_lights
      .iter()
      .map(|light| &light.light)
      .find(|light| light.controller == control && light.is_sun())
    {
      return sun.direction;
    }

    lights
      .iter()
      .filter(|light| light.is_sun())
      .fold(Vector3d::ZERO, |sum, light| {
        Vector3d::new(
          sum.x + light.direction.x,
          sum.y + light.direction.y,
          sum.z + light.direction.z,
        )
      })
      .normalize_or_zero()
  }

  /// Converts a light as xrLC loads it (`R_Light`).
  ///
  /// The energy is the mean of the diffuse colour, the colour is divided by it, the range is a tenth longer, and the
  /// falloff comes from the attenuation at that range.
  fn get_light(light: &LevelDynamicLight) -> LevelLight {
    // xrLC's x87 arithmetic gives an energy and colour a bit or two apart from these.
    let energy: f32 = (light.diffuse.r + light.diffuse.g + light.diffuse.b) / 3.0;
    let (diffuse, energy): (Vector3d, f32) = if energy.abs() > xrf_math::EPS_S {
      (
        Vector3d::new(
          light.diffuse.r / energy,
          light.diffuse.g / energy,
          light.diffuse.b / energy,
        ),
        energy,
      )
    } else {
      (Vector3d::ZERO, 0.0)
    };
    // xrLC flushes a subnormal result to zero, as for a directional light's tiny range.
    let range: f32 = Some(light.range * 1.1)
      .filter(|range| !range.is_subnormal())
      .unwrap_or(0.0);
    let range_squared: f32 = range * range;
    let direction: Vector3d = light.direction.normalize_safe();

    LevelLight {
      kind: if light.kind == LevelDynamicLight::KIND_DIRECTIONAL {
        LevelLight::KIND_DIRECTIONAL
      } else {
        LevelLight::KIND_POINT
      },
      level: 0,
      diffuse,
      position: light.position,
      direction,
      range,
      range_squared,
      falloff: 1.0
        / (range * (light.attenuation_0 + light.attenuation_1 * range + light.attenuation_2 * range_squared)),
      attenuation_constant: light.attenuation_0,
      attenuation_linear: light.attenuation_1,
      attenuation_quadratic: light.attenuation_2,
      energy,
      triangle: [Vector3d::ZERO; 3],
    }
  }
}
