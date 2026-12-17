mod fixtures;
mod icon_fingerprint;
mod icon_picture;
// On Windows the renderer compiles with the DXC an installed application ships, which a test has none of.
mod icon_render_config;
#[cfg(target_os = "macos")]
mod icon_renderer;
mod icon_settings;
mod scene_model;
