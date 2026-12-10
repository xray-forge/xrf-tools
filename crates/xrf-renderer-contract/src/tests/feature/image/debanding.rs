use crate::feature::image::display::render_debanding_mode::RenderDebandingMode;
use crate::feature::image::display::render_debanding_settings::RenderDebandingSettings;

fn smoothed() -> RenderDebandingSettings {
  RenderDebandingSettings {
    mode: RenderDebandingMode::Smoothed,
  }
}

#[test]
fn ships_the_sky_as_drawn() {
  let defaults: RenderDebandingSettings = RenderDebandingSettings::default();

  assert_eq!(defaults.mode, RenderDebandingMode::Off);
  assert!(!defaults.is_drawn());
  assert!(smoothed().is_drawn());
}
