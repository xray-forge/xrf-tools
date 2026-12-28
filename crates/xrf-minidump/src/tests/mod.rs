#[cfg(any(windows, target_os = "macos"))]
mod crash_child;
#[cfg(any(windows, target_os = "macos"))]
mod crash_dump;
mod dump_subject;
mod module_id;
mod symbol_directories;
