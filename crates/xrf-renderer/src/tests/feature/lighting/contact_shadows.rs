use xrf_math::glam::Vec4;
use xrf_renderer_contract::{
  RENDER_MAX_CONTACT_SHADOW_LIGHTS, RenderContactShadowMode, RenderContactShadowSettings, RenderGrassSettings,
  RenderShadowSettings,
};

use crate::feature::lighting::contact_shadows::contact_grass::ContactGrass;
use crate::feature::lighting::contact_shadows::contact_shadow_feature::ContactShadowFeature;
use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;

// The noise turns with the frame and comes back to its start; a ray spans an eighth of the drawn height at most.
#[test]
fn marches_by_the_settings_over_the_drawn_height() {
  let settings: RenderContactShadowSettings = RenderContactShadowSettings {
    mode: RenderContactShadowMode::ScreenSpace,
    intensity: 0.75,
    ..RenderContactShadowSettings::default()
  };
  let uniform =
    |frame: u32| ContactShadowUniform::new(&settings, Vec4::Z, 1600, frame, ContactGrass::default(), 0.7, false);

  assert_eq!(uniform(0).reach, 200.0);
  assert_eq!(uniform(0).intensity, settings.intensity);
  assert_eq!(uniform(0).steps, settings.steps);
  assert_eq!(uniform(0).noise, uniform(64).noise);
  assert_ne!(uniform(0).noise, uniform(1).noise);
  assert_eq!(uniform(0).stride, 2);
  assert_eq!(
    ContactShadowUniform::new(&settings, Vec4::Z, 1600, 0, ContactGrass::default(), 0.7, true).stride,
    1
  );
}

// The sun's march takes the frame's full size once the frame is drawn at half its resolved height or less, Performance's
// odd height rounded up among them; Balanced and above keep the half size.
#[test]
fn marches_at_full_size_under_half_size_upscaling() {
  assert!(ContactShadowFeature::is_half_scale_or_less(965, 1930));
  assert!(ContactShadowFeature::is_half_scale_or_less(966, 1931));
  assert!(ContactShadowFeature::is_half_scale_or_less(643, 1930));
  assert!(!ContactShadowFeature::is_half_scale_or_less(1135, 1930));
  assert!(!ContactShadowFeature::is_half_scale_or_less(1930, 1930));
}

// The lights' half asks only the contact shadows' own settings; the sun's asks its cascades too.
#[test]
fn marches_towards_the_lights_with_or_without_the_sun_shadows() {
  let screen_space: RenderContactShadowSettings = RenderContactShadowSettings {
    mode: RenderContactShadowMode::ScreenSpace,
    ..RenderContactShadowSettings::default()
  };
  let unshadowed: RenderShadowSettings = RenderShadowSettings {
    is_enabled: false,
    contact: screen_space,
    ..RenderShadowSettings::default()
  };

  assert_eq!(RenderContactShadowSettings::default().get_light_count(), 0);
  assert_eq!(screen_space.get_light_count(), 4);
  assert_eq!(
    RenderContactShadowSettings {
      lights: 99,
      ..screen_space
    }
    .get_light_count(),
    RENDER_MAX_CONTACT_SHADOW_LIGHTS
  );
  assert_eq!(
    RenderContactShadowSettings {
      intensity: 0.0,
      ..screen_space
    }
    .get_light_count(),
    0
  );
  assert!(!unshadowed.is_sun_contact_drawn());
  assert_eq!(unshadowed.contact.get_light_count(), 4);
  assert!(
    RenderShadowSettings {
      contact: RenderContactShadowSettings {
        lights: 0,
        ..screen_space
      },
      ..RenderShadowSettings::default()
    }
    .is_sun_contact_drawn()
  );
  assert_eq!(
    ContactShadowUniform::new(&screen_space, Vec4::Z, 1600, 0, ContactGrass::default(), 0.7, false).lights,
    4
  );
  assert_eq!(ContactShadowUniform::default().lights, 0);
}

// Grass hides a ray by its shadow's strength out to its shadows' radius, fading before it, and not at all where it is
// not drawn, casts none or takes none of the light.
#[test]
fn takes_grass_as_a_caster_by_its_shadows_strength() {
  let settings: RenderGrassSettings = RenderGrassSettings {
    is_shadowed: true,
    radius: 150.0,
    shadow_radius: 75.0,
    shadow_strength: 0.7,
    ..RenderGrassSettings::default()
  };
  let grass: ContactGrass = ContactGrass::new(&settings);
  let uniform: ContactShadowUniform = ContactShadowUniform::new(
    &RenderContactShadowSettings::default(),
    Vec4::Z,
    1600,
    0,
    grass,
    0.5,
    false,
  );

  assert_eq!((grass.reach, grass.strength), (75.0, 0.7));
  assert!(grass.fade_from > 0.0 && grass.fade_from < grass.reach);
  assert_eq!(
    (uniform.grass_reach, uniform.grass_fade_from, uniform.grass_strength),
    (grass.reach, grass.fade_from, grass.strength)
  );
  assert_eq!(uniform.foliage_strength, 0.5, "the leaves by their own");

  for (shadow_strength, taken) in [(2.0, 1.0), (f32::NAN, 1.0)] {
    assert_eq!(
      ContactGrass::new(&RenderGrassSettings {
        shadow_strength,
        ..settings
      })
      .strength,
      taken
    );
  }

  for unshadowed in [
    RenderGrassSettings {
      is_shadowed: false,
      ..settings
    },
    RenderGrassSettings {
      is_enabled: false,
      ..settings
    },
    RenderGrassSettings {
      shadow_strength: 0.0,
      ..settings
    },
  ] {
    assert_eq!(ContactGrass::new(&unshadowed), ContactGrass::default());
  }
}
