use xrf_renderer_core::{PassParameters, UniformBinding};

use crate::feature::scene::calibration::calibration_uniform::CalibrationUniform;

/// Bindings of the calibration props.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct CalibrationParameters {
  #[uniform]
  pub calibration: UniformBinding<CalibrationUniform>,
}
