//! What passes are built from: pipelines, the bindings of a view's camera and the shift of the top-down maps. A
//! feature's own passes live under `feature/`, and the window's under `window/`.

pub(crate) mod build;
pub(crate) mod toroidal_scroll;
pub(crate) mod view;
