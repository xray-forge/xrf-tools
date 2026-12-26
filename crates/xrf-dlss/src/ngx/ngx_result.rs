use xrf_error::{XrfError, XrfResult};

use crate::ngx::bindings::*;

/// Conversion of NGX's results to errors; the bindings only alias a result to an integer.
pub(crate) struct NgxResult;

impl NgxResult {
  /// Returns an error starting with `what` and giving NGX's reason when `result` is a failure.
  pub(crate) fn check(result: NVSDK_NGX_Result, what: &str) -> XrfResult<()> {
    if result == NVSDK_NGX_Result_NVSDK_NGX_Result_Success {
      return Ok(());
    }

    Err(XrfError::internal(format!(
      "{what}: {} ({result:#x})",
      Self::describe(result)
    )))
  }

  /// Returns NGX's reason for a failed result, as its headers explain it.
  #[expect(
    non_upper_case_globals,
    reason = "matches on the result constants under bindgen's C names"
  )]
  fn describe(result: NVSDK_NGX_Result) -> &'static str {
    match result {
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_FeatureNotSupported => {
        "the feature is not supported by this system, GPU or graphics API"
      }
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_PlatformError => "the graphics API, driver or system failed",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_FeatureAlreadyExists => "an identical feature already exists",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_FeatureNotFound => "no feature has the handle",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_InvalidParameter => "a parameter is invalid or missing",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_ScratchBufferTooSmall => "the scratch buffer is too small",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_NotInitialized => "NGX is not initialized",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_UnsupportedInputFormat => "an input's format is unsupported",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_RWFlagMissing => "an output is not writable as storage",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_MissingInput => "an input is missing",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_UnableToInitializeFeature => {
        "the feature cannot start, its runtime library likely not found"
      }
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_OutOfDate => "the driver or the runtime library is too old",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_OutOfGPUMemory => "the GPU is out of memory",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_UnsupportedFormat => "a buffer's format is unsupported",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_UnableToWriteToAppDataPath => "the application data path is not writable",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_UnsupportedParameter => "a parameter is unsupported",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_Denied => "NVIDIA has denied the feature to this application",
      NVSDK_NGX_Result_NVSDK_NGX_Result_FAIL_NotImplemented => "the feature is not implemented in this version",
      _ => "an unknown NGX error",
    }
  }
}
