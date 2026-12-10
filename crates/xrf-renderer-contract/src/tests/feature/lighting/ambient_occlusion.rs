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

#[test]
fn searches_with_gtao_unless_asked_for_vbao() {
  assert!(RenderAmbientOcclusionSettings::default().is_gtao());
  assert!(!vbao(8).is_gtao());
  assert!(!vbao(8).is_traced());
  assert_eq!(vbao(0).vbao.get_accumulation(), 1);
  assert_eq!(
    vbao(1000).vbao.get_accumulation(),
    RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION
  );

  // Each method's search is held to its range, never none.
  let wild: RenderAmbientOcclusionSettings = RenderAmbientOcclusionSettings {
    gtao: RenderAmbientOcclusionGtaoSettings { slices: 0, steps: 100 },
    vbao: RenderAmbientOcclusionVbaoSettings {
      slices: 100,
      steps: 0,
      ..RenderAmbientOcclusionVbaoSettings::default()
    },
    rtao: RenderAmbientOcclusionRtaoSettings { rays: 0 },
    ..RenderAmbientOcclusionSettings::default()
  };

  assert_eq!(
    (wild.gtao.get_slices(), wild.gtao.get_steps()),
    (
      RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.0,
      RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.1
    )
  );
  assert_eq!(
    (wild.vbao.get_slices(), wild.vbao.get_steps()),
    (
      RenderAmbientOcclusionVbaoSettings::SLICES_RANGE.1,
      RenderAmbientOcclusionVbaoSettings::STEPS_RANGE.0
    )
  );
  assert_eq!(wild.rtao.get_rays(), RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.0);
}
