//! What every feature's passes share: how they are built, what they bind of a view, the frame's lighting uniform, the
//! top-down maps' shift, the window's own passes, the texels standing in for what is not drawn, and `LevelPasses`, which
//! borrows every group's passes for a view. A feature's own passes live in its directory under `feature/`.

pub(crate) mod build;
pub(crate) mod frame_lighting;
pub(crate) mod level_passes;
pub(crate) mod stand_ins;
pub(crate) mod toroidal_scroll;
pub(crate) mod view;
pub(crate) mod window;
