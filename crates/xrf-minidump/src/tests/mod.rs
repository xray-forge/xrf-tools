#[cfg(any(windows, target_os = "macos"))]
mod crash_child;
#[cfg(any(windows, target_os = "macos"))]
mod crash_dump;
#[cfg(any(windows, target_os = "macos"))]
mod dump_subject;
mod module_id;
mod module_image;
mod symbol_directories;
