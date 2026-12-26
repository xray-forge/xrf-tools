/// DLSS quality mode, which sets the render size relative to the output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DlssQuality {
  /// DLAA: antialiasing at the output size.
  Native,
  /// About two thirds of each side.
  Quality,
  /// About 58% of each side.
  Balanced,
  /// Half of each side.
  Performance,
  /// A third of each side.
  UltraPerformance,
}

#[cfg(xrf_dlss_sdk)]
impl DlssQuality {
  /// Returns NGX's value for the mode.
  pub(crate) fn to_value(self) -> crate::ngx::bindings::NVSDK_NGX_PerfQuality_Value {
    use crate::ngx::bindings::*;

    match self {
      Self::Native => NVSDK_NGX_PerfQuality_Value_NVSDK_NGX_PerfQuality_Value_DLAA,
      Self::Quality => NVSDK_NGX_PerfQuality_Value_NVSDK_NGX_PerfQuality_Value_MaxQuality,
      Self::Balanced => NVSDK_NGX_PerfQuality_Value_NVSDK_NGX_PerfQuality_Value_Balanced,
      Self::Performance => NVSDK_NGX_PerfQuality_Value_NVSDK_NGX_PerfQuality_Value_MaxPerf,
      Self::UltraPerformance => NVSDK_NGX_PerfQuality_Value_NVSDK_NGX_PerfQuality_Value_UltraPerformance,
    }
  }
}
