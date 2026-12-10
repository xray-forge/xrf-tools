use xrf_renderer_contract::{RenderDebandingMode, RenderDebandingSettings, RenderViewOptions};

use crate::feature::weather::sky::deband::sky_deband::SkyDeband;

fn smoothed() -> RenderDebandingSettings {
  RenderDebandingSettings {
    mode: RenderDebandingMode::Smoothed,
  }
}

fn options_with(debanding: RenderDebandingSettings) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.show.is_sky_visible = true;
  options.features.debanding = debanding;

  options
}

// Nothing is debanded while the engine's sky is asked for, no sky is shown, unlit or in wireframe.
#[test]
fn debands_only_a_sky_shown_lit_and_solid() {
  assert!(SkyDeband::is_asked(&options_with(smoothed())));
  assert!(!SkyDeband::is_asked(&options_with(RenderDebandingSettings::default())));

  for change in [
    |options: &mut RenderViewOptions| options.show.is_sky_visible = false,
    |options: &mut RenderViewOptions| options.mode.is_lit = false,
    |options: &mut RenderViewOptions| options.mode.is_wireframe = true,
  ] {
    let mut options: RenderViewOptions = options_with(smoothed());

    change(&mut options);

    assert!(!SkyDeband::is_asked(&options));
  }
}
