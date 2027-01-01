use std::f32::consts::PI;
use std::sync::Arc;

use xray_spawn::SpawnId;
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLight, RenderLightSpot, RenderLightVolumetrics};
use xrf_visual::{LightDescription, LightKind, LightMotion, LightSource, LightVolumetric};

use crate::light::xray_light_import::XrayLightImport;

fn spot() -> LightDescription {
  LightDescription {
    kind: LightKind::Spot,
    position: Vector3d::new(1.0, 2.0, 3.0),
    direction: Vector3d::new(0.0, -1.0, 0.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [1.0, 0.5, 0.25],
    range: 4.0,
    range_jitter: 1.5,
    cone: PI / 2.0,
    near: 0.2,
    projector: Some(Arc::from("lights\\lights_lamp")),
    animator: None,
    animator_scale: 0.0,
    is_shadowed: true,
    source: LightSource::Lamp,
    volumetric: None,
  }
}

fn with_shafts(is_asked: bool) -> LightDescription {
  LightDescription {
    volumetric: Some(LightVolumetric {
      is_asked,
      quality: 0.5,
      intensity: 0.4,
      distance: 1.0,
    }),
    ..spot()
  }
}

fn import_shafts(light: &LightDescription, engine: XrayEngine) -> RenderLightVolumetrics {
  XrayLightImport::import(light, engine).volumetrics
}

#[test]
fn places_a_spot_with_half_its_cone_and_the_range_it_jitters_to() {
  let light: RenderLight = XrayLightImport::import(&spot(), XrayEngine::Vanilla);

  assert_eq!(light.position, Vec3::new(1.0, 2.0, 3.0));
  assert_eq!((light.range, light.max_range), (4.0, 5.5));
  assert_eq!(light.shadow_near_plane, 0.2);
  assert!(light.is_shadowed && !light.is_baked);
  assert_eq!(
    light.spot,
    Some(RenderLightSpot {
      direction: Vec3::NEG_Y,
      right: Vec3::X,
      outer_angle: PI / 4.0,
      projector: Some(Arc::from("lights\\lights_lamp")),
    })
  );

  let point: RenderLight = XrayLightImport::import(
    &LightDescription {
      kind: LightKind::Point,
      source: LightSource::Level,
      ..spot()
    },
    XrayEngine::Vanilla,
  );

  assert!(point.spot.is_none() && point.is_baked);
}

#[test]
fn sizes_the_bulb_by_what_gives_the_light() {
  let of = |source: LightSource| {
    XrayLightImport::import(&LightDescription { source, ..spot() }, XrayEngine::Vanilla).source_radius
  };

  assert_eq!(of(LightSource::Lamp), 0.05);
  assert_eq!(of(LightSource::Level), 0.05);
  assert_eq!(of(LightSource::Campfire { id: SpawnId(7) }), 0.25);
  assert_eq!(
    of(LightSource::Artefact {
      is_detector_hidden: true
    }),
    0.15
  );
  assert_eq!(
    of(LightSource::Zone {
      id: SpawnId(4),
      motion: Some(LightMotion {
        name: String::from("fireball.anm"),
        height: 0.7,
      }),
      is_lit_in_slow_mode: false,
    }),
    0.5
  );
}

// The engine draws 99 slices over the depth that its quality stretches, each adding a fortieth of the scaled colour.
// Vanilla scales the colour up by the quality, which cancels it.
#[test]
fn gives_the_vanilla_engines_shafts_to_the_lights_that_ask() {
  let asked: RenderLightVolumetrics = import_shafts(&with_shafts(true), XrayEngine::Vanilla);

  assert!(asked.is_enabled);
  assert!((asked.intensity - 99.0 / 40.0 * 0.4).abs() < 1e-5);
  assert_eq!(asked.fade_rate, 0.0);

  for light in [with_shafts(false), spot()] {
    let silent: RenderLightVolumetrics = import_shafts(&light, XrayEngine::Vanilla);

    assert!(!silent.is_enabled);
    assert!((silent.intensity - 99.0 / 40.0).abs() < 1e-5, "the engine's default");
  }
}

#[test]
fn gives_the_extended_engines_shafts_to_every_light_that_describes_them() {
  let extended: RenderLightVolumetrics = import_shafts(&with_shafts(false), XrayEngine::Extended);
  let point: RenderLightVolumetrics = import_shafts(
    &LightDescription {
      kind: LightKind::Point,
      ..with_shafts(true)
    },
    XrayEngine::Extended,
  );

  assert!(extended.is_enabled && point.is_enabled);
  assert!((extended.intensity - 99.0 * 0.6 / 40.0 / 3.0).abs() < 1e-5);
  assert!((point.intensity - extended.intensity * 0.2).abs() < 1e-5);
  assert_eq!((extended.fade_start, extended.fade_rate), (20.0, 0.01));
  assert!(!import_shafts(&spot(), XrayEngine::Extended).is_enabled);
}
