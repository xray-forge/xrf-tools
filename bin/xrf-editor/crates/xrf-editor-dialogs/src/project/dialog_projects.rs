use xrf_editor_core::session::Sessions;

use crate::project::OpenedDialogProject;

/// Open dialogs projects, each held by the tool that opened it.
pub type DialogProjects = Sessions<OpenedDialogProject>;
