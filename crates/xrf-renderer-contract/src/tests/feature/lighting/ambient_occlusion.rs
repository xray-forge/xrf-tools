use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_gtao_settings::RenderAmbientOcclusionGtaoSettings;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_method::RenderAmbientOcclusionMethod;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_rtao_settings::RenderAmbientOcclusionRtaoSettings;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_settings::RenderAmbientOcclusionSettings;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_vbao_settings::{
  RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION, RenderAmbientOcclusionVbaoSettings,
};

fn vbao(accumulation: u32) -> RenderAmbientOcclusionSettings {
  RenderAmbientOcclusionSettings {
    method: RenderAmbientOcclusionMethod::Vbao,
    vbao: RenderAmbientOcclusionVbaoSettings {
      accumulation,
      ..RenderAmbientOcclusionVbaoSettings::default()
    },
    ..RenderAmbientOcclusionSettings::default()
  }
}

/// `settings` as the renderer receives them, held to the schema's bounds.
fn held(mut settings: RenderAmbientOcclusionSettings) -> RenderAmbientOcclusionSettings {
  settings.hold_to_bounds();

  settings
}

#[test]
fn searches_with_gtao_unless_asked_for_vbao() {
  assert!(RenderAmbientOcclusionSettings::default().is_gtao());
  assert!(!vbao(8).is_gtao());
  assert!(!vbao(8).is_traced());
  assert_eq!(held(vbao(0)).vbao.accumulation, 1);
  assert_eq!(
    held(vbao(1000)).vbao.accumulation,
    RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION
  );

  // Each method's search is held to its range, never none.
  let wild: RenderAmbientOcclusionSettings = held(RenderAmbientOcclusionSettings {
    gtao: RenderAmbientOcclusionGtaoSettings { slices: 0, steps: 100 },
    vbao: RenderAmbientOcclusionVbaoSettings {
      slices: 100,
      steps: 0,
      ..RenderAmbientOcclusionVbaoSettings::default()
    },
    rtao: RenderAmbientOcclusionRtaoSettings { rays: 0 },
    ..RenderAmbientOcclusionSettings::default()
  });

  assert_eq!(
    (wild.gtao.slices, wild.gtao.steps),
    (
      RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.0,
      RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.1
    )
  );
  assert_eq!(
    (wild.vbao.slices, wild.vbao.steps),
    (
      RenderAmbientOcclusionVbaoSettings::SLICES_RANGE.1,
      RenderAmbientOcclusionVbaoSettings::STEPS_RANGE.0
    )
  );
  assert_eq!(wild.rtao.rays, RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.0);
}
