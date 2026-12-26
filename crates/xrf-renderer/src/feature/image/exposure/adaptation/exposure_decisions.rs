use crate::feature::image::exposure::adaptation::exposure_metering::ExposureMetering;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;

/// Exposure values of a view's frame, decided before other units prepare: whether the passes read the adapted scale,
/// the pre-exposure of this frame and the last, and the last metering of linear lighting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ExposureDecisions {
  pub is_adapting: bool,
  pub pre_exposure: PreExposure,
  pub metering: ExposureMetering,
}
