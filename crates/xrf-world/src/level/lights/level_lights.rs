use std::time::Duration;

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLightState, RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_renderer_xray_import::XrayLightImport;
use xrf_visual::{EngineSpace, LightDescription, LightSource};

use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::level::lights::light_conditions::LightConditions;
use crate::random_generator::RandomGenerator;

/// Lights of a level in its scene: its own, those its objects give, and those a host lists.
///
/// The scene holds each light as it is placed. What changes with time is told anew every frame ([`Self::list_states`]):
/// colour animations, the jitter of a zone's range, campfires and zones that go out, and lights carried by a motion.
pub(crate) struct LevelLights {
  /// Engine of the level, whose rules give a light its shafts.
  engine: XrayEngine,
  handles: ProxyAllocator<RenderPlacedLight>,
  /// Lights that some frame draws otherwise than they are placed, each where its motion last carried it.
  changing: HashMap<ProxyHandle<RenderPlacedLight>, LightDescription>,
  random: RandomGenerator,
}

impl LevelLights {
  const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

  pub(crate) fn new(engine: XrayEngine) -> Self {
    Self {
      engine,
      handles: ProxyAllocator::new(),
      changing: HashMap::new(),
      random: RandomGenerator::new(Self::SEED),
    }
  }

  /// Sets the engine of the lights placed from now on.
  pub(crate) fn set_engine(&mut self, engine: XrayEngine) {
    self.engine = engine;
  }

  /// Returns a handle to place a new light at.
  pub(crate) fn allocate(&mut self) -> ProxyHandle<RenderPlacedLight> {
    self.handles.allocate()
  }

  /// Places `light` at `handle`, or replaces the one there.
  pub(crate) fn place(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    handle: ProxyHandle<RenderPlacedLight>,
    light: LightDescription,
  ) {
    updates.push(RenderSceneUpdate::SetLight {
      handle,
      light: XrayLightImport::import(&light, self.engine),
    });

    if Self::is_changing(&light) {
      self.changing.insert(handle, light);
    } else {
      self.changing.remove(&handle);
    }
  }

  /// Removes the light at `handle`, which no light is placed at again.
  pub(crate) fn remove(&mut self, updates: &mut Vec<RenderSceneUpdate>, handle: ProxyHandle<RenderPlacedLight>) {
    self.handles.free(handle);
    self.changing.remove(&handle);
    updates.push(RenderSceneUpdate::RemoveLight(handle));
  }

  /// Lists the names of the object motions that carry a light.
  pub(crate) fn list_motions(&self) -> impl Iterator<Item = &str> {
    self
      .changing
      .values()
      .filter_map(|light| light.source.get_motion())
      .map(|motion| motion.name.as_str())
  }

  /// Returns how the lights that change are drawn at `time`, the level's clock.
  ///
  /// Each call jitters the ranges anew, as `UpdateIdleLight` does every frame.
  pub(crate) fn list_states(
    &mut self,
    time: Duration,
    mut conditions: LightConditions<'_>,
  ) -> HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState> {
    let Self { changing, random, .. } = self;

    changing
      .iter_mut()
      .map(|(handle, light)| {
        Self::carry(light, conditions.motions);

        let state: RenderLightState = RenderLightState {
          position: Vec3::from(light.position),
          color: match &light.animator {
            Some(animator) => animator.get_color_at(time) * light.animator_scale,
            None => Vec3::from(light.color),
          },
          range: if light.range_jitter == 0.0 {
            light.range
          } else {
            light.range + random.between(-light.range_jitter, light.range_jitter)
          },
          share: Self::get_share(&light.source, &mut conditions),
        };

        (*handle, state)
      })
      .collect()
  }

  /// Returns whether some frame may draw `light` otherwise than it is placed.
  fn is_changing(light: &LightDescription) -> bool {
    light.animator.is_some()
      || light.range_jitter != 0.0
      || match &light.source {
        LightSource::Campfire { .. } => true,
        LightSource::Zone {
          motion,
          is_lit_in_slow_mode,
          ..
        } => motion.is_some() || !is_lit_in_slow_mode,
        LightSource::Artefact { is_detector_hidden } => *is_detector_hidden,
        _ => false,
      }
  }

  /// Moves a light over its zone where a motion carries it (`UpdateIdleLight`). It stays where it is while that motion
  /// is read.
  fn carry(light: &mut LightDescription, motions: &HashMap<String, ObjectMotionPose>) {
    let Some(motion) = light.source.get_motion() else {
      return;
    };
    let Some(pose) = motions.get(&motion.name) else {
      return;
    };
    let at: Vec3 = EngineSpace::mirror(pose.transform.w_axis.truncate() + Vec3::Y * motion.height);

    light.position = Vector3d::new(at.x, at.y, at.z);
  }

  /// Returns the visible share of a light of `source`.
  ///
  /// A campfire's light fades with its switching (`UpdateWorkload`), a torrid zone's goes out in the zone's slow mode
  /// (`o_switch_2_slow`), and that of an artefact only a detector reveals shows with its model.
  fn get_share(source: &LightSource, conditions: &mut LightConditions<'_>) -> f32 {
    match source {
      LightSource::Campfire { id } => conditions.campfires.get_light_share(*id),
      LightSource::Zone {
        id,
        is_lit_in_slow_mode: false,
        ..
      } if conditions.slow_zones.contains(id) => 0.0,
      LightSource::Artefact {
        is_detector_hidden: true,
      } if !conditions.is_detector_hidden_lit => 0.0,
      _ => 1.0,
    }
  }
}
