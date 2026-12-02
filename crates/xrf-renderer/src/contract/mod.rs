//! Types crossing IPC to the page: renderer settings and GPU, view options and feature settings (`feature/`), reports,
//! captures, overlays, selection and viewports. The native host's window layer (`layer/`) never crosses and is not
//! mirrored.

pub(crate) mod capture;
pub(crate) mod feature;
pub(crate) mod layer;
pub(crate) mod overlay;
pub(crate) mod render_color;
pub(crate) mod report;
pub(crate) mod settings;
pub(crate) mod view;
pub(crate) mod viewport;
