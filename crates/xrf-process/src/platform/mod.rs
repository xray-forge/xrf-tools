//! System calls behind the crate's interface: each type here has one implementation per system.

#[cfg(target_os = "linux")]
mod linux_process;
#[cfg(target_os = "macos")]
mod macos_activity;
#[cfg(target_os = "macos")]
mod macos_process;
mod process_image;
#[cfg(unix)]
mod unix_exit;
#[cfg(unix)]
mod unix_library;
#[cfg(unix)]
mod unix_streams;
#[cfg(not(target_os = "macos"))]
mod unthrottled_activity;
#[cfg(windows)]
mod windows_error;
#[cfg(windows)]
mod windows_exit;
#[cfg(windows)]
mod windows_library;
#[cfg(windows)]
mod windows_process;
#[cfg(windows)]
mod windows_streams;

#[cfg(target_os = "linux")]
pub(crate) use linux_process::PlatformProcess;
#[cfg(target_os = "macos")]
pub(crate) use macos_activity::PlatformActivity;
#[cfg(target_os = "macos")]
pub(crate) use macos_process::PlatformProcess;
pub(crate) use process_image::ProcessImage;
#[cfg(unix)]
pub(crate) use unix_exit::PlatformExit;
#[cfg(unix)]
pub(crate) use unix_library::PlatformLibrary;
#[cfg(unix)]
pub(crate) use unix_streams::PlatformStreams;
#[cfg(not(target_os = "macos"))]
pub(crate) use unthrottled_activity::PlatformActivity;
#[cfg(windows)]
pub(crate) use windows_exit::PlatformExit;
#[cfg(windows)]
pub(crate) use windows_library::PlatformLibrary;
#[cfg(windows)]
pub(crate) use windows_process::PlatformProcess;
#[cfg(windows)]
pub(crate) use windows_streams::PlatformStreams;
