use crate::feature::weather::fog::render_fog_mode::RenderFogMode;
use crate::feature::weather::fog::render_fog_settings::RenderFogSettings;

// The height fog, scattering as the pack ships it.
fn scattered_height_fog() -> RenderFogSettings {
  RenderFogSettings {
    mode: RenderFogMode::Height,
    scattering: 0.7,
    ..RenderFogSettings::default()
  }
}

#[test]
fn ships_the_distance_fog_with_the_height_fog_strengths() {
  let defaults: RenderFogSettings = RenderFogSettings::default();

  assert_eq!(defaults.mode, RenderFogMode::Distance);
  assert_eq!(
    (
      defaults.height,
      defaults.density,
      defaults.sun_color,
      defaults.scattering
    ),
    (8.0, 0.4, 0.1, 0.0)
  );
  assert!(!defaults.is_height_fog() && !defaults.is_scattered());
  assert!(
    !RenderFogSettings {
      mode: RenderFogMode::Height,
      ..defaults
    }
    .is_scattered()
  );
  assert!(scattered_height_fog().is_scattered());
  assert!(
    !RenderFogSettings {
      scattering: 0.0,
      ..scattered_height_fog()
    }
    .is_scattered()
  );
}
