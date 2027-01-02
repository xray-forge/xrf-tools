use xrf_level_source::LevelConsoleDefaults;
use xrf_renderer_contract::{RenderExposureSettings, RenderViewOptions, RenderWaterMode};
use xrf_world::WorldToggles;

use crate::renderer::LevelMapLook;

#[test]
fn shows_no_spawned_object_by_default_and_each_group_asked_for() {
  let toggles: WorldToggles = LevelMapLook::default().to_world_toggles();

  assert_eq!(
    [
      toggles.is_spawned_props,
      toggles.is_spawned_items,
      toggles.is_spawned_weapons,
      toggles.is_spawned_lamps,
    ],
    [false; 4]
  );

  let toggles: WorldToggles = LevelMapLook {
    is_spawned_weapons: true,
    ..LevelMapLook::default()
  }
  .to_world_toggles();

  assert!(toggles.is_spawned_weapons && !toggles.is_spawned_props);
}

#[test]
fn hides_what_the_map_leaves_out_of_the_renderers_default_view() {
  let mut whole: RenderViewOptions = RenderViewOptions::default();

  whole.features.water.mode = RenderWaterMode::FlatColor;

  assert_eq!(
    LevelMapLook::default().to_view_options(LevelConsoleDefaults::default()),
    whole,
    "the default map leaves out nothing of the view"
  );

  let options: RenderViewOptions = LevelMapLook {
    is_watered: false,
    is_shadowed: false,
    is_lit: false,
    is_wallmarked: false,
    ..LevelMapLook::default()
  }
  .to_view_options(LevelConsoleDefaults::default());

  assert!(!options.features.water.is_enabled);
  assert!(!options.features.shadows.is_enabled);
  assert!(!options.features.lights.is_enabled);
  assert!(!options.show.is_wallmarked);
}

#[test]
fn takes_the_light_and_exposure_of_the_look_and_else_of_the_games_console() {
  let options: RenderViewOptions = LevelMapLook {
    console: LevelConsoleDefaults {
      sun_scale: Some(2.0),
      ..LevelConsoleDefaults::default()
    },
    ..LevelMapLook::default()
  }
  .to_view_options(LevelConsoleDefaults {
    tonemap_middle_gray: Some(1.5),
    sun_scale: Some(3.0),
    image_gamma: Some(1.2),
    ..LevelConsoleDefaults::default()
  });

  assert_eq!(
    options.features.exposure,
    RenderExposureSettings {
      middle_gray: 1.5,
      ..RenderExposureSettings::default()
    }
  );
  assert_eq!(
    (
      options.features.light_scales.sun,
      options.features.light_scales.sky_light
    ),
    (2.0, 1.0)
  );
  assert_eq!(options.features.corrections.gamma, 1.2);
}
