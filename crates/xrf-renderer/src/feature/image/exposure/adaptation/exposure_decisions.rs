use crate::feature::image::exposure::adaptation::exposure_metering::ExposureMetering;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;

/// What a view's exposure decided for its frame, prepared before every other unit so each reads this frame's choice:
/// whether the passes read the adapted scale, the scale the frame's light is written at and the last frame's, and what
/// linear lighting's histogram last metered, which the game's pictures and the display transforms are shown by.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ExposureDecisions {
  pub is_adapting: bool,
  pub pre_exposure: PreExposure,
  pub metering: ExposureMetering,
}
