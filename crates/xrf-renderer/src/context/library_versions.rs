use std::path::{Path, PathBuf};

use xrf_dlss::Dlss;
use xrf_renderer_contract::{LibraryLocator, RenderLibraries};

/// Returns the versions of this build's graphics libraries, finding the DLSS runtime through `libraries`.
pub(crate) fn describe_libraries(libraries: &dyn LibraryLocator) -> RenderLibraries {
  let library: Option<String> = Dlss::IS_BUILT
    .then(|| locate_dlss_runtime(libraries))
    .flatten()
    .and_then(|path| read_file_version(&path));

  RenderLibraries { dlss: library }
}

/// Returns the path of the DLSS runtime library the application ships, if any.
pub(crate) fn locate_dlss_runtime(libraries: &dyn LibraryLocator) -> Option<PathBuf> {
  libraries.locate_library(Dlss::RUNTIME_LIBRARY)
}

/// Reads a Windows library's file version (`major.minor.build.revision`) from its version resource, or `None` without
/// one.
#[cfg(windows)]
#[expect(
  unsafe_code,
  reason = "reads the library's version resource through Win32, which has no safe binding"
)]
pub(crate) fn read_file_version(path: &Path) -> Option<String> {
  use std::os::windows::ffi::OsStrExt;

  use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
  };
  use windows::core::{PCWSTR, w};

  let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
  let name: PCWSTR = PCWSTR(wide.as_ptr());
  // SAFETY: `name` is a NUL-terminated path that outlives each call, and `block` has the size the first call returned.
  // The fixed info `VerQueryValueW` points at lies inside `block`, which outlives the read; it is copied out unaligned,
  // since a `Vec<u8>` promises no alignment, and only after its reported length is checked to cover it.
  unsafe {
    let size: u32 = GetFileVersionInfoSizeW(name, None);

    if size == 0 {
      return None;
    }

    let mut block: Vec<u8> = vec![0; size as usize];

    GetFileVersionInfoW(name, None, size, block.as_mut_ptr().cast()).ok()?;

    let mut info: *mut std::ffi::c_void = std::ptr::null_mut();
    let mut length: u32 = 0;

    if !VerQueryValueW(block.as_ptr().cast(), w!("\\"), &raw mut info, &raw mut length).as_bool()
      || info.is_null()
      || (length as usize) < size_of::<VS_FIXEDFILEINFO>()
    {
      return None;
    }

    let fixed: VS_FIXEDFILEINFO = std::ptr::read_unaligned(info as *const VS_FIXEDFILEINFO);

    Some(format!(
      "{}.{}.{}.{}",
      fixed.dwFileVersionMS >> 16,
      fixed.dwFileVersionMS & 0xffff,
      fixed.dwFileVersionLS >> 16,
      fixed.dwFileVersionLS & 0xffff
    ))
  }
}

/// Returns `None`: libraries have no version resource outside Windows.
#[cfg(not(windows))]
pub(crate) fn read_file_version(_path: &Path) -> Option<String> {
  None
}
