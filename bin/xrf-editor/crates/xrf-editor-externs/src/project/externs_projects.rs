use xrf_editor_core::session::Sessions;
use xrf_externs::ExternsProject;

/// Open externs projects, each held by the tool that opened it.
pub type ExternsProjects = Sessions<ExternsProject>;
