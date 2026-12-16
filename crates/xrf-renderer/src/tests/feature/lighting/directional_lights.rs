use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderDirectionalLight, RenderLightsSettings};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::lights::asks::light_gates::LightGates;
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::lights::light_key::LightKey;

/// What a view standing at `eye` asks of a scene holding no light of its own, lit from afar by `lights`.
fn ask(eye: Vec3, is_enabled: bool, lights: &[RenderDirectionalLight]) -> LightAsks {
  LightAsks::pick(
    &LevelLights::new(),
    LightsFrame {
      camera: CameraView::new(
        eye,
        glam::camera::rh::view::look_at_mat4(eye, eye + Vec3::Z, Vec3::Y),
        24.0,
        1.0,
        0.1,
        10.0,
      ),
      settings: RenderLightsSettings {
        is_enabled,
        ..RenderLightsSettings::default()
      },
      engine: XrayEngine::Vanilla,
      lod: (0.0, 0.0),
      sway_amplitude: 0.0,
      casters: None,
      is_linear: true,
      is_specular_linear: true,
      anchor: None,
      is_falloff_inverse_square: true,
      light_scale: 1.0,
      is_cut: false,
      time: LevelTime::default(),
    },
    LightGates {
      campfire_shares: &HashMap::default(),
      slow_zones: &HashSet::default(),
      is_detector_hidden_lit: true,
    },
  )
  .with_directional(lights)
}

#[test]
fn lights_a_view_from_afar_wherever_it_looks() {
  let eye: Vec3 = Vec3::new(50.0, 2.0, -30.0);
  // One from behind what the view looks at, one from behind the eye.
  let lights: [RenderDirectionalLight; 2] =
    [Vec3::NEG_Z, Vec3::new(0.6, 0.0, 0.8)].map(|direction| RenderDirectionalLight {
      direction,
      color: Vec3::new(2.0, 1.0, 0.5),
    });
  let asks: LightAsks = ask(eye, true, &lights);

  assert_eq!(
    asks.in_view.iter().map(|it| it.key).collect::<Vec<LightKey>>(),
    vec![LightKey::Directional(0), LightKey::Directional(1)]
  );

  for (it, light) in asks.in_view.iter().zip(&lights) {
    let bound: Vec4 = it.bound;

    // It stands against the way its light travels, all the view sees within its reach.
    assert!((eye - it.basis.position).normalize().abs_diff_eq(light.direction, 1e-4));
    assert!(bound.truncate().distance(eye) + 10.0 < bound.w);
  }

  assert!(ask(eye, false, &lights).in_view.is_empty(), "a view drawing no lights");
}
