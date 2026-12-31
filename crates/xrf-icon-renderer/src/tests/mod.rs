mod authored_models;
mod fixtures;
mod icon_fingerprint;
mod icon_picture;
mod icon_render_config;
// On Windows the renderer needs the DXC of an installed application, which tests do not have.
#[cfg(target_os = "macos")]
mod icon_renderer;
mod icon_renderer_sink;
mod icon_settings;
mod item_render_edit;
mod scene_model;
