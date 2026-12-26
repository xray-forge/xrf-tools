use xrf_editor_core::session::Sessions;
use xrf_vfs::XrayRoots;

/// Roots of each open model browser, kept apart from the models it opens.
pub type VisualBrowses = Sessions<XrayRoots>;
