//! Types crossing IPC to the page: renderer settings and GPU, view options and feature settings (`feature/`), reports,
//! captures, overlays, selection and viewports. The native host's window UI overlay (`ui_overlay/`) never crosses and
//! is not mirrored.

pub(crate) mod capture;
pub(crate) mod feature;
pub(crate) mod overlay;
pub(crate) mod render_color;
pub(crate) mod report;
pub(crate) mod settings;
pub(crate) mod ui_overlay;
pub(crate) mod view;
pub(crate) mod viewport;
