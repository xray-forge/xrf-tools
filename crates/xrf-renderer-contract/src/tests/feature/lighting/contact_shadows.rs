use crate::feature::lighting::render_contact_shadow_mode::RenderContactShadowMode;
use crate::feature::lighting::render_contact_shadow_settings::RenderContactShadowSettings;

#[test]
fn draws_only_in_screen_space_with_every_strength_above_none() {
  let screen_space: RenderContactShadowSettings = RenderContactShadowSettings {
    mode: RenderContactShadowMode::ScreenSpace,
    ..RenderContactShadowSettings::default()
  };

  assert!(!RenderContactShadowSettings::default().is_drawn());
  assert!(screen_space.is_drawn());
  assert!(
    !RenderContactShadowSettings {
      length: 0.0,
      ..screen_space
    }
    .is_drawn()
  );
  assert!(
    !RenderContactShadowSettings {
      intensity: 0.0,
      ..screen_space
    }
    .is_drawn()
  );
  assert!(
    !RenderContactShadowSettings {
      thickness: 0.0,
      ..screen_space
    }
    .is_drawn()
  );
}
