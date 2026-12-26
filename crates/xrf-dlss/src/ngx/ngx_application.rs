use std::ffi::{CStr, CString, OsStr, c_char};
use std::path::{Path, PathBuf};
use std::ptr;

use crate::ngx::bindings::*;

/// Application as NGX identifies it: its project, its engine, and the directories NGX loads runtime libraries from.
#[derive(Clone, Debug)]
pub(crate) struct NgxApplication {
  runtime: Vec<PathBuf>,
}

impl NgxApplication {
  /// NGX project ID of the application.
  const PROJECT: &'static CStr = c"7a00e63c-9ae5-469d-b829-c449b105a48a";

  /// Log target of NGX's messages.
  const LOG_TARGET: &'static str = "xrf_dlss::ngx";

  /// Creates an application whose runtime libraries are in the directory `runtime`.
  ///
  /// Without one NGX finds none: the SDK's directory on the build machine is never searched.
  pub(crate) fn new(runtime: Option<&Path>) -> Self {
    Self {
      runtime: runtime.map(Self::strip_verbatim_prefix).into_iter().collect(),
    }
  }

  pub(crate) fn get_project(&self) -> &'static CStr {
    Self::PROJECT
  }

  pub(crate) fn get_engine_version(&self) -> CString {
    CString::new(env!("CARGO_PKG_VERSION")).expect("the package's version holds no zero byte")
  }

  /// Runs `callback` with NGX's description of the application and `feature`, valid only during the call.
  pub(crate) fn with_feature_info<T>(
    &self,
    feature: NVSDK_NGX_Feature,
    callback: impl FnOnce(&NVSDK_NGX_FeatureDiscoveryInfo) -> T,
  ) -> T {
    let engine_version: CString = self.get_engine_version();
    let data_path: Vec<wchar_t> = Self::encode_wide(std::env::temp_dir().as_os_str());
    let runtime: Vec<Vec<wchar_t>> = self
      .runtime
      .iter()
      .map(|path| Self::encode_wide(path.as_os_str()))
      .collect();
    let runtime_pointers: Vec<*const wchar_t> = runtime.iter().map(|path| path.as_ptr()).collect();
    let common = NVSDK_NGX_FeatureCommonInfo {
      PathListInfo: NVSDK_NGX_PathListInfo {
        Path: runtime_pointers.as_ptr(),
        Length: runtime_pointers.len() as u32,
      },
      InternalData: ptr::null_mut(),
      // NGX's own messages are logged only while the debug level is on.
      LoggingInfo: NVSDK_NGX_LoggingInfo {
        LoggingCallback: Some(Self::log_message),
        MinimumLoggingLevel: if log::log_enabled!(target: Self::LOG_TARGET, log::Level::Debug) {
          NVSDK_NGX_Logging_Level_NVSDK_NGX_LOGGING_LEVEL_VERBOSE
        } else {
          NVSDK_NGX_Logging_Level_NVSDK_NGX_LOGGING_LEVEL_OFF
        },
        DisableOtherLoggingSinks: true,
      },
    };
    let info = NVSDK_NGX_FeatureDiscoveryInfo {
      SDKVersion: NVSDK_NGX_Version_NVSDK_NGX_Version_API,
      FeatureID: feature,
      Identifier: NVSDK_NGX_Application_Identifier {
        IdentifierType: NVSDK_NGX_Application_Identifier_Type_NVSDK_NGX_Application_Identifier_Type_Project_Id,
        v: NVSDK_NGX_Application_Identifier_v {
          ProjectDesc: NVSDK_NGX_ProjectIdDescription {
            ProjectId: Self::PROJECT.as_ptr(),
            EngineType: NVSDK_NGX_EngineType_NVSDK_NGX_ENGINE_TYPE_CUSTOM,
            EngineVersion: engine_version.as_ptr(),
          },
        },
      },
      ApplicationDataPath: data_path.as_ptr(),
      FeatureInfo: &raw const common,
    };

    callback(&info)
  }

  /// Removes Windows' `\\?\` verbatim prefix from a local path, because NGX finds nothing under one.
  fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();

    match text.strip_prefix(r"\\?\") {
      Some(plain) if !plain.starts_with(r"UNC\") => PathBuf::from(plain),
      _ => path.to_path_buf(),
    }
  }

  /// Writes an NGX message to the log, as NGX's logging callback.
  unsafe extern "C" fn log_message(
    message: *const c_char,
    _level: NVSDK_NGX_Logging_Level,
    _source: NVSDK_NGX_Feature,
  ) {
    if message.is_null() {
      return;
    }

    // SAFETY: NGX hands its callback a terminated message, checked not null above, for the call's length.
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();

    log::debug!(target: Self::LOG_TARGET, "{}", text.trim_end());
  }

  /// Encodes a zero-terminated wide string for NGX: UTF-16 on Windows, UTF-32 elsewhere.
  #[cfg(target_os = "windows")]
  fn encode_wide(text: &OsStr) -> Vec<wchar_t> {
    use std::os::windows::ffi::OsStrExt;

    text.encode_wide().chain([0]).collect()
  }

  /// Encodes a zero-terminated wide string for NGX: UTF-16 on Windows, UTF-32 elsewhere.
  #[cfg(not(target_os = "windows"))]
  fn encode_wide(text: &OsStr) -> Vec<wchar_t> {
    text
      .to_string_lossy()
      .chars()
      .chain(['\0'])
      .map(|unit| unit as wchar_t)
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use super::NgxApplication;

  #[test]
  fn drops_the_verbatim_prefix_ngx_finds_nothing_under() {
    assert_eq!(
      NgxApplication::strip_verbatim_prefix(Path::new(r"\\?\C:\Games\xrf\dlss")),
      PathBuf::from(r"C:\Games\xrf\dlss")
    );
    assert_eq!(
      NgxApplication::strip_verbatim_prefix(Path::new(r"C:\Games\xrf\dlss")),
      PathBuf::from(r"C:\Games\xrf\dlss"),
      "a plain path is kept as it is"
    );
  }

  #[test]
  fn keeps_a_verbatim_network_path_whole() {
    // `\\?\UNC\server\share` does not become a drive path without its prefix, so it is passed unchanged.
    assert_eq!(
      NgxApplication::strip_verbatim_prefix(Path::new(r"\\?\UNC\server\share\dlss")),
      PathBuf::from(r"\\?\UNC\server\share\dlss")
    );
  }

  #[test]
  fn ends_a_wide_string_with_a_zero() {
    let wide = NgxApplication::encode_wide(std::ffi::OsStr::new("dlss"));

    assert_eq!(wide.len(), 5);
    assert_eq!(wide.last().copied(), Some(0));
  }
}
