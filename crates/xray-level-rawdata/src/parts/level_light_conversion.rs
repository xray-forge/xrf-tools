use xray_editable_level::{
  EditableCustomObject, EditableLevelValue, EditableLightObject, EditableObjectPart, EditableObjectTransform,
};
use xray_level::{LevelDynamicLight, LevelFile, LevelLight, LevelLightsFile};
use xrf_math::{Vector2d, Vector3d};

use crate::level_decompile_context::LevelDecompileContext;

/// Converts a level's lights, from `build.lights` and the bundle's `fsL_LIGHT_DYNAMIC`, back to the scene's
/// `light.part`.
///
/// The Build hands each light to the compiler as static, dynamic or both (`SceneBuilder::BuildLight`). Static ones go
/// into `build.lights` by layer, chunk 0 for `$static` and 1 for `$hemi`, with the diffuse divided by its energy and
/// the range times 1.1. Dynamic ones go into `fsL_LIGHT_DYNAMIC` unchanged. Brightness apart from colour, fuzzy points
/// and a dynamic light's control are lost.
pub struct LevelLightConversion;

impl LevelLightConversion {
  /// Authored layers of `build.lights`.
  const LAYERS: [LevelLightLayer; 2] = [
    LevelLightLayer {
      chunk: 0,
      control: EditableLightObject::STATIC_CONTROL,
    },
    LevelLightLayer {
      chunk: 1,
      control: EditableLightObject::HEMI_CONTROL,
    },
  ];

  /// Largest difference between the diffuse of a static light, after its energy round trip, and of its dynamic twin.
  const DIFFUSE_TOLERANCE: f32 = 1e-5;

  /// Decompiles the light part of a level, with a new scene's tool data.
  ///
  /// Each point light of an authored layer gives a light, which affects dynamic lighting too where a dynamic light
  /// matches its position and diffuse. Each remaining dynamic point light gives one under `$static`. A fuzzy light
  /// comes back as one light per point.
  pub fn decompile(
    lights: Option<&LevelLightsFile>,
    level: &LevelFile,
    context: &mut LevelDecompileContext,
  ) -> EditableObjectPart<EditableLightObject> {
    let dynamics: Vec<&LevelDynamicLight> = level
      .lights
      .as_ref()
      .map(|chunk| {
        chunk
          .lights
          .iter()
          .filter(|light| light.kind == LevelDynamicLight::KIND_POINT)
          .collect()
      })
      .unwrap_or_default();
    let mut taken: Vec<bool> = vec![false; dynamics.len()];
    let mut objects: Vec<EditableLightObject> = Vec::new();

    for LevelLightLayer { chunk, control } in Self::LAYERS {
      let compiled = lights
        .into_iter()
        .flat_map(|file| Self::get_chunk_lights(file, chunk))
        .filter(|light| light.kind == LevelLight::KIND_POINT);

      for light in compiled {
        let diffuse: Vector3d = &light.diffuse * light.energy;
        let twin: Option<usize> = (0..dynamics.len()).find(|&index| {
          !taken[index]
            && dynamics[index].position == light.position
            && Self::get_diffuse(dynamics[index]).distance(&diffuse)
              <= Self::DIFFUSE_TOLERANCE * diffuse.length().max(1.0)
        });
        let mut object: EditableLightObject = match twin {
          Some(index) => {
            taken[index] = true;

            let mut object: EditableLightObject = Self::from_dynamic(dynamics[index], context);

            object.flags |= EditableLightObject::AFFECT_STATIC;
            object
          }
          None => {
            let mut object: EditableLightObject = Self::new_light(light.position, &diffuse, context);

            object.range = Self::get_saved_range(light.range);
            object.attenuation = [
              light.attenuation_constant,
              light.attenuation_linear,
              light.attenuation_quadratic,
            ];
            object
          }
        };

        object.control = control;
        objects.push(object);
      }
    }

    for (index, dynamic) in dynamics.iter().enumerate() {
      if !taken[index] {
        objects.push(Self::from_dynamic(dynamic, context));
      }
    }

    let mut part: EditableObjectPart<EditableLightObject> = EditableObjectPart::new(context.guid, objects);

    if let Some(direction) = Self::get_sun_direction(level) {
      part.tool_data.section_mut(EditableLightObject::MAIN_SECTION).set(
        EditableLightObject::SUN_DIRECTION_KEY,
        EditableLevelValue::format_vector2(&direction),
      );
    }

    part
  }

  /// Returns the hemisphere quality that generated the sky of chunk 1 (`SceneBuilder::BuildHemiLights`): 0 to 3 for 1,
  /// 26, 91 or 196 lights, `None` for another count.
  pub fn get_hemi_quality(lights: &LevelLightsFile) -> Option<u8> {
    let sky: usize = Self::get_chunk_lights(lights, 1)
      .filter(|light| light.kind != LevelLight::KIND_POINT)
      .count();

    [1, 26, 91, 196]
      .into_iter()
      .position(|count| count == sky)
      .map(|quality| quality as u8)
  }

  /// Returns the sun quality that generated the sun of chunk 2 (`SceneBuilder::BuildSun`): 0 to 3 for 1, 3, 4 or 7
  /// samples a side, `None` for another count.
  pub fn get_sun_quality(lights: &LevelLightsFile) -> Option<u8> {
    let sun: usize = Self::get_chunk_lights(lights, 2).count();

    [1, 9, 16, 49]
      .into_iter()
      .position(|count| count == sun)
      .map(|quality| quality as u8)
  }

  /// Returns the light tool's `sun_shadow_dir`, pitch then heading in radians, from the dynamic sun, the heading in
  /// `[0, 2π)`.
  fn get_sun_direction(level: &LevelFile) -> Option<Vector2d> {
    let sun: &LevelDynamicLight = level.lights.as_ref()?.lights.iter().find(|light| light.is_sun())?;
    let heading: f32 = (-sun.direction.x).atan2(sun.direction.z);

    Some(Vector2d::new(
      sun.direction.y.clamp(-1.0, 1.0).asin(),
      if heading < 0.0 {
        heading + std::f32::consts::TAU
      } else {
        heading
      },
    ))
  }

  fn get_chunk_lights(lights: &LevelLightsFile, chunk: u32) -> impl Iterator<Item = &LevelLight> {
    lights
      .chunks
      .iter()
      .filter(move |layer| layer.get_id() == chunk)
      .flat_map(|layer| layer.get_lights())
  }

  fn get_diffuse(light: &LevelDynamicLight) -> Vector3d {
    Vector3d::new(light.diffuse.r, light.diffuse.g, light.diffuse.b)
  }

  /// Decompiles a dynamic point light, under `$static`.
  fn from_dynamic(light: &LevelDynamicLight, context: &mut LevelDecompileContext) -> EditableLightObject {
    let mut object: EditableLightObject = Self::new_light(light.position, &Self::get_diffuse(light), context);

    object.flags = EditableLightObject::AFFECT_DYNAMIC;
    object.range = light.range;
    object.attenuation = [light.attenuation_0, light.attenuation_1, light.attenuation_2];
    object.cone = light.phi;
    object
  }

  /// Creates a light at `position`, splitting `diffuse` into brightness and colour.
  ///
  /// Brightness is the channel of the largest magnitude with its sign, so a darkening light stays one.
  fn new_light(position: Vector3d, diffuse: &Vector3d, context: &mut LevelDecompileContext) -> EditableLightObject {
    let mut object: EditableLightObject = EditableLightObject::new(EditableCustomObject::new(
      context.names.get_next("light"),
      EditableObjectTransform {
        position,
        rotation: Vector3d::ZERO,
        scale: Vector3d::new(1.0, 1.0, 1.0),
      },
    ));
    let brightness: f32 = [diffuse.x, diffuse.y, diffuse.z]
      .into_iter()
      .fold(0.0, |strongest: f32, channel| {
        if channel.abs() > strongest.abs() {
          channel
        } else {
          strongest
        }
      });

    if brightness == 0.0 {
      object.brightness = 0.0;
    } else {
      object.brightness = brightness;
      object.color = [
        diffuse.x / brightness,
        diffuse.y / brightness,
        diffuse.z / brightness,
        0.0,
      ];
    }

    object
  }

  /// Returns the authored range of a static light: the float nearest `compiled / 1.1` that multiplies back to the same
  /// bits, else that quotient.
  fn get_saved_range(compiled: f32) -> f32 {
    let quotient: f32 = compiled / 1.1;

    [0, 1, -1, 2, -2]
      .into_iter()
      .map(|step: i32| f32::from_bits(quotient.to_bits().wrapping_add_signed(step)))
      .find(|range| (range * 1.1).to_bits() == compiled.to_bits())
      .unwrap_or(quotient)
  }
}

/// Authored light layer: its `build.lights` chunk and the control of its lights.
struct LevelLightLayer {
  chunk: u32,
  control: u32,
}
