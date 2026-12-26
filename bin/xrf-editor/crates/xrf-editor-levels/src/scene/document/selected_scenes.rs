use xrf_editor_core::session::Sessions;

use crate::scene::SelectedScene;

/// Open Level Editor scenes, each held by the tool that opened it and read again on the pool when a commit moves one of
/// its files.
pub type SelectedScenes = Sessions<SelectedScene>;
