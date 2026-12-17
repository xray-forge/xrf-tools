//! Window hosts viewports draw into: one per platform for native windows, and one of no screen.

pub(crate) mod hosted_window;
#[cfg(target_os = "macos")]
pub(crate) mod macos_window_host;
pub(crate) mod offscreen_window_host;
#[cfg(windows)]
pub(crate) mod win32_window_host;
pub(crate) mod window_host_builder;
