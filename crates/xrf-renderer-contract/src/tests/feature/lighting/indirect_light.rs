use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::render_indirect_light_mode::RenderIndirectLightMode;
use crate::feature::lighting::render_indirect_light_settings::RenderIndirectLightSettings;

fn screen_space() -> RenderIndirectLightSettings {
  RenderIndirectLightSettings {
    mode: RenderIndirectLightMode::ScreenSpace,
    ..RenderIndirectLightSettings::default()
  }
}

#[test]
fn gathers_only_in_screen_space_with_an_intensity() {
  assert_eq!(
    RenderIndirectLightSettings::default().mode,
    RenderIndirectLightMode::Ambient
  );
  assert_eq!(RenderIndirectLightSettings::default().intensity, 1.0);
  assert!(!RenderIndirectLightSettings::default().is_drawn());
  assert!(screen_space().is_drawn());
  assert!(
    !RenderIndirectLightSettings {
      intensity: 0.0,
      ..screen_space()
    }
    .is_drawn()
  );
}

// The steps past the occlusion's radius are held to their range, never none.
#[test]
fn holds_its_steps_to_their_range() {
  let held = |steps: u32| {
    let mut settings: RenderIndirectLightSettings = RenderIndirectLightSettings {
      steps,
      ..screen_space()
    };

    settings.hold_to_bounds();

    settings.steps
  };

  assert_eq!((held(0), held(100)), RenderIndirectLightSettings::STEPS_RANGE);
}
