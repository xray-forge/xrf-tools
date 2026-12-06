use xrf_editor_core::session::Sessions;
use xrf_export::ExportsProject;

/// The exports projects open, each held by the tool that opened it.
pub type ExportsProjects = Sessions<ExportsProject>;
