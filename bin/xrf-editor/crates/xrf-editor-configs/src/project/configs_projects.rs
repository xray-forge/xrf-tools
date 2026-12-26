use xrf_editor_core::session::Sessions;

use crate::project::ConfigsProject;

/// Open configs projects, each held by the tool that opened it.
pub type ConfigsProjects = Sessions<ConfigsProject>;
