//! What passes are built from: pipelines, the bindings of a view's camera and the shift of the top-down maps. The
//! passes themselves live with their features, under `feature/`.

pub(crate) mod build;
pub(crate) mod toroidal_scroll;
pub(crate) mod view;
