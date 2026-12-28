#![expect(unsafe_code, reason = "names a symbol only the linker defines")]

unsafe extern "C" {
  /// First byte of the linked image, as each system's linker names it.
  #[cfg_attr(windows, link_name = "__ImageBase")]
  #[cfg_attr(target_os = "macos", link_name = "_mh_execute_header")]
  #[cfg_attr(target_os = "linux", link_name = "__executable_start")]
  safe static IMAGE_START: u8;
}

/// Executable of the calling process, as the system loaded it.
pub(crate) struct ProcessImage;

impl ProcessImage {
  pub(crate) fn get_load_address() -> usize {
    (&raw const IMAGE_START).addr()
  }
}
