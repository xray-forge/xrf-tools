/// Light shaft settings from a light's owner (`IRender_Light::set_volumetric` and its quality, intensity and distance).
///
/// The vanilla engine draws shafts with these values, only when `is_asked` is set by a lamp's spawn flag or a zone's
/// `idle_light_volumetric`. The extended engine draws them for every shadowed light with settings, using its own
/// constants (`ps_ssfx_volumetric`). The quality and the distance cancel out of how bright vanilla shafts are.
#[derive(Clone, Debug, PartialEq)]
pub struct LightVolumetric {
  pub is_asked: bool,
  pub quality: f32,
  pub intensity: f32,
  pub distance: f32,
}
