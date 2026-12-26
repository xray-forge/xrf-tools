use xrf_editor_core::session::Sessions;
use xrf_level_source::SelectedLevel;

/// Open levels, each held by the tool that opened it and read again on the pool when a commit moves one of its files.
pub type SelectedLevels = Sessions<SelectedLevel>;
