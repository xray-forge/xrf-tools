mod fixtures;
mod icon_fingerprint;
mod icon_picture;
mod icon_render_config;
// On Windows the renderer compiles with the DXC an installed application ships, which a test has none of.
#[cfg(target_os = "macos")]
mod icon_renderer;
mod icon_renderer_sink;
mod icon_settings;
mod item_render_edit;
mod scene_model;
