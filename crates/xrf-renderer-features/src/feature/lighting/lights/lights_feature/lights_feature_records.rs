use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{RenderLight, get_light_specular};
use xrf_renderer_core::FrameEncoder;
use xrf_renderer_scene::{LevelLights, LightKey, anchored_light, authored_light};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::lights::records::light_shafts::LightShafts;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;

/// Share of a light's range at which its falloff reaches zero, `L_R` in `r3_rendertarget_accum_point.cpp`.
const FALLOFF_RANGE: f32 = 0.95;

impl LightsFeature {
  /// Writes the records of the lights a view picked, nearest first and faded, in view space.
  ///
  /// A shadowed light is written only once its faces are drawn, with their squares of the atlas (`shadows`).
  pub fn write_lights(
    &mut self,
    encoder: &mut FrameEncoder,
    lights: &LevelLights,
    shadows: &LevelLightShadows,
    asks: &LightAsks,
  ) {
    let LightsFrame {
      camera,
      settings,
      is_linear,
      is_specular_linear,
      anchor,
      is_falloff_inverse_square,
      light_scale,
      ..
    } = asks.frame;

    self.begin(settings);

    let is_shadowing: bool = asks.frame.is_shadowing();

    if settings.is_enabled {
      let eye: Vec3 = camera.position;

      self.set_excess(asks.excess);

      for it in &asks.in_view {
        let light: Option<&RenderLight> = match it.key {
          LightKey::Directional(index) => asks.directional.get(index),
          key @ LightKey::Placed(_) => lights.get(key),
        };
        let Some(light) = light else {
          continue;
        };
        let set: Option<&LightShadowSet> = if is_shadowing && light.is_shadowed {
          // As in the engine, a shadowed light is not lit until its faces are drawn.
          match shadows.get_set(it.key) {
            Some(set) => Some(set),
            None => continue,
          }
        } else {
          None
        };
        // The fades scale the light linearly in either model. At the anchored levels the colour is anchored over the
        // ambient. At the anchored and physical levels the specular weight follows the light; at the authored levels it
        // follows the authored colour, as `hmodel_terms` adds it in display values.
        let authored: Vec3 = it.state.color * it.fades.whole * it.state.share;
        let color: Vec3 = match anchor {
          Some(under) => anchored_light(authored, under),
          None => authored_light(authored, is_linear),
        };
        let specular: f32 = if is_specular_linear {
          get_light_specular(color, true)
        } else {
          get_light_specular(authored, false)
        };
        // A directional light never falls off.
        let range: f32 = match it.key {
          LightKey::Directional(_) => f32::INFINITY,
          LightKey::Placed(_) => it.state.range * it.state.share * FALLOFF_RANGE,
        };
        // Under the inverse square, intensity follows the range squared. Holding it to the range the light is
        // placed with keeps a flicker of the range at the window's edge, instead of flashing the whole pool each frame.
        let held: f32 = if is_falloff_inverse_square {
          Self::get_range_hold(light.range, it.state.range)
        } else {
          1.0
        };
        let mut record: LightRecord = LightRecord::of(
          lights.get_projector(it.key),
          light,
          it,
          color * held,
          specular * held,
          range,
          camera.view,
        );

        // Scaled after the specular weight, which is a curve of the unscaled colour (`get_light_specular`).
        record.color *= light_scale;

        if let Some(set) = set {
          let atlas: f32 = LevelLightShadows::ATLAS_SIZE as f32;

          record.shadow = Vec4::new(set.near, set.far, set.faces.len() as f32, record.shadow.w);
          // Only lights with shafts scatter; any other would glow in the dark as a ball of fog.
          record.scatter.x = LightShafts::find_density(light, &it.basis, eye, &settings).unwrap_or(0.0);
          record.scatter.y = shadows.get_translucent_strength(it.key);

          for (face, state) in set.faces.iter().enumerate() {
            record.faces[face] = Vec4::new(
              state.tile.x as f32 / atlas,
              state.tile.y as f32 / atlas,
              state.tile.size as f32 / atlas,
              it.fades.faces[face],
            );
          }
        }

        let is_pushed: bool = if set.is_some() {
          self.push_shadowed(record)
        } else {
          self.push(record)
        };

        if !is_pushed {
          break;
        }
      }
    }

    self.write(encoder, &camera, shadows.get_atlas_use());
  }

  /// Returns the scale that keeps a light's inverse-square intensity at its range this frame, `current`, equal to that
  /// at the `range` it is placed with: the ratio of their squares.
  pub(crate) fn get_range_hold(range: f32, current: f32) -> f32 {
    if current > 0.0 && range > 0.0 {
      (range / current).powi(2)
    } else {
      1.0
    }
  }
}
