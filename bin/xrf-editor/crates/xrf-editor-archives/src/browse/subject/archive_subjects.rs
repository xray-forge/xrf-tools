use xrf_editor_core::session::Sessions;

use crate::browse::ArchiveSubject;

/// Subjects open in the explorers, each held by the tool that opened it.
pub type ArchiveSubjects = Sessions<ArchiveSubject>;
