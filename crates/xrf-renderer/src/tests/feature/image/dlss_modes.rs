use xrf_dlss::DlssRayPreset;

use crate::contract::feature::image::resolve::render_ray_reconstruction_preset::RenderRayReconstructionPreset;
use crate::contract::feature::image::resolve::render_upscaling_settings::RenderUpscalingSettings;
use crate::feature::image::resolve::dlss::dlss_modes::DlssModes;

fn modes(ray_reconstruction_preset: RenderRayReconstructionPreset) -> DlssModes {
  DlssModes {
    upscaling: RenderUpscalingSettings {
      ray_reconstruction_preset,
      ..RenderUpscalingSettings::default()
    },
    is_light_linear: false,
  }
}

fn linear_modes(ray_reconstruction_preset: RenderRayReconstructionPreset) -> DlssModes {
  DlssModes {
    is_light_linear: true,
    ..modes(ray_reconstruction_preset)
  }
}

#[test]
fn leaves_nvidias_pick_to_nvidia_outside_the_physical_light() {
  assert_eq!(
    modes(RenderRayReconstructionPreset::Default).get_ray_preset(),
    DlssRayPreset::Default
  );
}

#[test]
fn picks_e_for_nvidias_pick_under_the_physical_light() {
  assert_eq!(
    linear_modes(RenderRayReconstructionPreset::Default).get_ray_preset(),
    DlssRayPreset::E
  );
}

#[test]
fn keeps_a_model_asked_for_under_either_light() {
  for (asked, model) in [
    (RenderRayReconstructionPreset::D, DlssRayPreset::D),
    (RenderRayReconstructionPreset::E, DlssRayPreset::E),
    (RenderRayReconstructionPreset::F, DlssRayPreset::F),
  ] {
    assert_eq!(modes(asked).get_ray_preset(), model);
    assert_eq!(linear_modes(asked).get_ray_preset(), model);
  }
}
