use xrf_editor_core::session::Sessions;

use crate::file::SpawnSession;

/// Spawns open in the editors, each held by the tool that opened it.
pub type SpawnFiles = Sessions<SpawnSession>;
