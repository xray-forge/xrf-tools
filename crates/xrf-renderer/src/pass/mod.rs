//! Shared parts of every feature's passes: pipeline building, view bindings, the lighting uniform, the shift of the
//! top-down maps, the window's passes and stand-in textures. A feature's own passes live under `feature/`.

pub(crate) mod build;
pub(crate) mod frame_lighting;
pub(crate) mod level_passes;
pub(crate) mod stand_ins;
pub(crate) mod toroidal_scroll;
pub(crate) mod view;
pub(crate) mod window;
