//! Building the main window: its geometry, its build kind and its browser extensions.

mod geometry;
mod main_window;
mod webview_extensions;
mod window_build_kind;

#[cfg(test)]
mod tests;

pub(crate) use main_window::MainWindow;
