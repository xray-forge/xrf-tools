mod annotations;
mod fixtures;
mod level_map_look;
mod level_map_picture;
// On Windows the renderer needs the DXC of an installed application, which tests do not have.
#[cfg(target_os = "macos")]
mod level_map_renderer;
mod level_map_renderer_sink;
mod level_map_request;
mod level_map_tiles;
mod level_map_volume;
mod level_map_weather;
