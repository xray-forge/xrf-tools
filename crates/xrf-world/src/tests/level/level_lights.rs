//! How the lights that change are drawn from frame to frame.

use std::sync::Arc;
use std::time::Duration;

use xray_spawn::SpawnId;
use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderLightState, RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{LightAnimatorDescription, LightAnimatorKey, LightDescription, LightKind, LightMotion, LightSource};

use crate::level::effects::level_campfires::LevelCampfires;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::level::lights::level_lights::LevelLights;
use crate::level::lights::light_conditions::LightConditions;

fn lamp() -> LightDescription {
  LightDescription {
    kind: LightKind::Point,
    position: Vector3d::new(1.0, 2.0, 3.0),
    direction: Vector3d::new(0.0, 0.0, -1.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [0.5; 3],
    range: 4.0,
    range_jitter: 0.0,
    cone: 0.0,
    near: 0.0,
    projector: None,
    animator: None,
    animator_scale: 1.0,
    is_shadowed: false,
    source: LightSource::Lamp,
    volumetric: None,
  }
}

fn place(lights: &mut LevelLights, light: LightDescription) -> ProxyHandle<RenderPlacedLight> {
  let handle: ProxyHandle<RenderPlacedLight> = lights.allocate();

  lights.place(&mut Vec::new(), handle, light);

  handle
}

fn list_states(
  lights: &mut LevelLights,
  time: f32,
  motions: &HashMap<String, ObjectMotionPose>,
  is_detector_hidden_lit: bool,
) -> HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState> {
  lights.list_states(
    Duration::from_secs_f32(time),
    LightConditions {
      campfires: &mut LevelCampfires::new(),
      slow_zones: &HashSet::new(),
      motions,
      is_detector_hidden_lit,
    },
  )
}

#[test]
fn states_only_the_lights_that_change_until_they_are_removed() {
  let mut lights: LevelLights = LevelLights::new(XrayEngine::Vanilla);

  place(&mut lights, lamp());

  let flickering: ProxyHandle<RenderPlacedLight> = place(
    &mut lights,
    LightDescription {
      range_jitter: 1.0,
      ..lamp()
    },
  );

  let states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState> =
    list_states(&mut lights, 0.0, &HashMap::new(), true);

  assert_eq!(states.keys().collect::<Vec<_>>(), [&flickering]);

  let mut updates: Vec<RenderSceneUpdate> = Vec::new();

  lights.remove(&mut updates, flickering);

  assert!(matches!(updates[..], [RenderSceneUpdate::RemoveLight(removed)] if removed == flickering));
  assert!(list_states(&mut lights, 0.0, &HashMap::new(), true).is_empty());
}

#[test]
fn jitters_a_range_anew_each_frame_within_what_the_light_reaches() {
  let mut lights: LevelLights = LevelLights::new(XrayEngine::Vanilla);
  let handle: ProxyHandle<RenderPlacedLight> = place(
    &mut lights,
    LightDescription {
      range_jitter: 1.0,
      ..lamp()
    },
  );
  let ranges: Vec<f32> = (0..200)
    .map(|_| list_states(&mut lights, 0.0, &HashMap::new(), true)[&handle].range)
    .collect();

  assert!(ranges.iter().all(|range| (3.0..=5.0).contains(range)));
  assert!(ranges.iter().any(|range| *range < 3.5) && ranges.iter().any(|range| *range > 4.5));
}

#[test]
fn plays_a_colour_animation_by_the_levels_clock() {
  let mut lights: LevelLights = LevelLights::new(XrayEngine::Vanilla);
  let handle: ProxyHandle<RenderPlacedLight> = place(
    &mut lights,
    LightDescription {
      animator: Some(Arc::new(LightAnimatorDescription {
        fps: 10.0,
        frame_count: 20,
        keys: vec![
          LightAnimatorKey {
            frame: 0,
            color: [0.0; 3],
          },
          LightAnimatorKey {
            frame: 10,
            color: [200.0, 100.0, 50.0],
          },
        ],
      })),
      animator_scale: 0.01,
      ..lamp()
    },
  );
  let states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState> =
    list_states(&mut lights, 2.55, &HashMap::new(), true);

  assert!(states[&handle].color.abs_diff_eq(Vec3::new(1.0, 0.5, 0.25), 1e-5));
}

// The motion is of engine space, whose `z` runs the other way.
#[test]
fn carries_a_zones_light_over_its_motion_whenever_that_is_read() {
  let mut lights: LevelLights = LevelLights::new(XrayEngine::Vanilla);
  let handle: ProxyHandle<RenderPlacedLight> = place(
    &mut lights,
    LightDescription {
      source: LightSource::Zone {
        id: SpawnId(4),
        motion: Some(LightMotion {
          name: String::from("fireball.anm"),
          height: 0.5,
        }),
        is_lit_in_slow_mode: false,
      },
      ..lamp()
    },
  );
  let pose: ObjectMotionPose = ObjectMotionPose {
    transform: Mat4::from_translation(Vec3::new(10.0, 20.0, 30.0)),
    velocity: Vec3::ZERO,
  };

  assert_eq!(lights.list_motions().collect::<Vec<&str>>(), ["fireball.anm"]);
  assert_eq!(
    list_states(&mut lights, 0.0, &HashMap::new(), true)[&handle].position,
    Vec3::new(1.0, 2.0, 3.0)
  );
  assert_eq!(
    list_states(
      &mut lights,
      0.0,
      &HashMap::from_iter([(String::from("fireball.anm"), pose)]),
      true
    )[&handle]
      .position,
    Vec3::new(10.0, 20.5, -30.0)
  );

  // A motion read again leaves the light where it last was.
  assert_eq!(
    list_states(&mut lights, 0.0, &HashMap::new(), true)[&handle].position,
    Vec3::new(10.0, 20.5, -30.0)
  );
}

#[test]
fn lights_an_artefact_only_a_detector_reveals_with_its_model() {
  let mut lights: LevelLights = LevelLights::new(XrayEngine::Vanilla);
  let handle: ProxyHandle<RenderPlacedLight> = place(
    &mut lights,
    LightDescription {
      source: LightSource::Artefact {
        is_detector_hidden: true,
      },
      ..lamp()
    },
  );

  for (is_lit, share) in [(false, 0.0), (true, 1.0)] {
    assert_eq!(
      list_states(&mut lights, 0.0, &HashMap::new(), is_lit)[&handle].share,
      share
    );
  }
}
