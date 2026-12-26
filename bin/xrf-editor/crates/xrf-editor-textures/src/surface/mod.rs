//! Drawing a texture on a plane, a sphere or a cube with the native renderer.

pub(crate) mod commands;
mod render;
mod request;

pub(crate) use render::TextureRenderSource;
pub(crate) use request::{TextureSurfaceAlpha, TextureSurfaceShape, TexturesShowRequest};
