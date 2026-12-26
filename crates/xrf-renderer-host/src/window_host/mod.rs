//! Window hosts that viewports draw into: one for each platform's native windows, and an offscreen one.

pub(crate) mod hosted_window;
#[cfg(target_os = "macos")]
pub(crate) mod macos_window_host;
pub(crate) mod offscreen_window_host;
#[cfg(windows)]
pub(crate) mod win32_window_host;
pub(crate) mod window_host_builder;
