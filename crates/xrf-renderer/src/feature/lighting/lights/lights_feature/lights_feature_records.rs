use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::get_light_specular;
use xrf_visual::{LightAnimatorDescription, LightDescription};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::light_shafts::LightShafts;
use crate::feature::lighting::lights::records::volumetric_lights_uniform::VolumetricLightsUniform;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;
use crate::frame::frame_encoder::FrameEncoder;
use crate::lighting::lamp::light_animation::get_animated_color;
use crate::lighting::srgb::{anchored_light, authored_light};
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::light_volume_textures::LightVolumeTextures;

/// What a light's falloff reaches zero at, a share of its range: `L_R` (`r3_rendertarget_accum_point.cpp`).
const FALLOFF_RANGE: f32 = 0.95;

impl LightsFeature {
  /// Writes out of a scene's `lights` those a view picked, nearest first, animated and faded as the engine would, in the
  /// camera's view space; a shadowed one only once its faces are drawn, with their squares of the atlas (`shadows`).
  pub(crate) fn write_lights(
    &mut self,
    encoder: &mut FrameEncoder,
    lights: &LevelLights,
    shadows: &LevelLightShadows,
    asks: &LightAsks,
  ) {
    let LightsFrame {
      camera,
      settings,
      engine,
      is_linear,
      is_specular_linear,
      anchor,
      is_falloff_inverse_square,
      light_scale,
      time,
      ..
    } = asks.frame;
    let volume_textures: LightVolumeTextures = lights.get_volume_textures();

    self.begin(settings, VolumetricLightsUniform::new(volume_textures.noise, time));

    let is_shadowing: bool = asks.frame.is_shadowing();

    if settings.is_enabled {
      let eye: Vec3 = camera.position;

      self.set_excess(asks.excess);

      for it in &asks.in_view {
        let light: Option<&LightDescription> = match it.key {
          LightKey::Directional(index) => asks.directional.get(index),
          key => lights.get(key),
        };
        let Some(light) = light else {
          continue;
        };
        // Only a level light is shadowed: a placed one stands unshadowed.
        let set: Option<&LightShadowSet> = match it.key.get_level() {
          // The engine never lights a shadowed light without its map: it waits for its faces.
          Some(handle) if is_shadowing && light.is_shadowed => match shadows.get_set(handle) {
            Some(set) => Some(set),
            None => continue,
          },
          _ => None,
        };
        // The authored colour faded, a fade a share of the light, linear in either model; as light, its strength kept
        // as the weather's lights keep theirs, or at the anchored levels anchored over the ambient. Its specular weight
        // follows the light at the anchored and physical levels, else the engine's over the authored colour, which the
        // authored levels add to the diffuse in display values as the engine does (`hmodel_terms`).
        let authored: Vec3 = Self::get_color(lights.get_animators(), light, time) * it.fades.whole * it.share;
        let color: Vec3 = match anchor {
          Some(under) => anchored_light(authored, under),
          None => authored_light(authored, is_linear),
        };
        let specular: f32 = if is_specular_linear {
          get_light_specular(color, true)
        } else {
          get_light_specular(authored, false)
        };
        let jittered: f32 = Self::roll_frame_range(light, || self.next_random());
        // A directional light is as bright everywhere, its falloff reaching zero nowhere.
        let range: f32 = match it.key {
          LightKey::Directional(_) => f32::INFINITY,
          _ => jittered * it.share * FALLOFF_RANGE,
        };
        // Under the inverse square a light's intensity follows its range squared: its strength is held to its own
        // range, so an idle light's jitter strays only the window's edge, as under the engine's falloff, rather than
        // flash the whole pool each frame by the square of its stray.
        let held: f32 = if is_falloff_inverse_square {
          Self::get_jitter_hold(light.range, jittered)
        } else {
          1.0
        };
        let mut record: LightRecord = LightRecord::of(
          lights.get_projectors(),
          light,
          it,
          color * held,
          specular * held,
          range,
          camera.view,
        );

        // Scaled after the specular weight, which the engine's light takes as a curve of the unscaled colour
        // (`get_light_specular`).
        record.color *= light_scale;

        let shafts: Option<LightShafts> = set.and_then(|_| LightShafts::find(light, &it.basis, eye, engine, &settings));

        if let Some(set) = set {
          let atlas: f32 = LevelLightShadows::ATLAS_SIZE as f32;

          record.shadow = Vec4::new(set.near, set.far, set.faces.len() as f32, record.shadow.w);
          // Only the shadowed lights the level gives shafts scatter, as thickly as their shafts: a campfire or a wall
          // lamp lighting the whole air about it would glow through the dark as a ball of fog.
          record.scatter.x = shafts.as_ref().map_or(0.0, LightShafts::get_density);
          record.scatter.y = it
            .key
            .get_level()
            .map_or(0.0, |handle| shadows.get_translucent_strength(handle));

          for (face, state) in set.faces.iter().enumerate() {
            record.faces[face] = Vec4::new(
              state.tile.x as f32 / atlas,
              state.tile.y as f32 / atlas,
              state.tile.size as f32 / atlas,
              it.fades.faces[face],
            );
          }
        }

        let pushed: Option<u32> = if set.is_some() {
          self.push_shadowed(record)
        } else {
          self.push(record)
        };
        let Some(index) = pushed else {
          break;
        };

        if let Some(shafts) = &shafts
          && let Some((volume, slices)) = shafts.find_volume(
            &it.basis,
            &record,
            index,
            camera.view,
            engine,
            volume_textures.projector,
          )
        {
          self.push_volume(volume, slices);
        }
      }
    }

    self.write(encoder, &camera, settings.shadow_filter, shadows.get_atlas_use());
  }

  /// Its colour this frame: animated where it names an animation.
  fn get_color(animators: &[LightAnimatorDescription], light: &LightDescription, time: LevelTime) -> Vec3 {
    match light.animator.and_then(|animator| animators.get(animator as usize)) {
      Some(animator) => get_animated_color(animator, time) * light.animator_scale,
      None => Vec3::from(light.color),
    }
  }

  /// What a light's colour is multiplied by under the inverse square to give at its `jittered` range what it gives at
  /// its own `range`: their squares' ratio, one for a light that does not stray.
  pub(crate) fn get_jitter_hold(range: f32, jittered: f32) -> f32 {
    if jittered > 0.0 && range > 0.0 {
      (range / jittered).powi(2)
    } else {
      1.0
    }
  }

  /// `UpdateIdleLight`: a light's range this frame, strayed by its jitter at the next of the view's `random` numbers.
  fn roll_frame_range(light: &LightDescription, random: impl FnOnce() -> u64) -> f32 {
    if light.range_jitter == 0.0 {
      return light.range;
    }

    let unit: f32 = (random() >> 40) as f32 / (1u64 << 24) as f32;

    light.range + light.range_jitter * (unit * 2.0 - 1.0)
  }
}
