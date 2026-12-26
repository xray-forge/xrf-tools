//! Chunks of a visual, grouped by what carries them: every visual (`visual`), a standalone mesh (`mesh`), a skeleton
//! (`skeleton`) or a level visual (`level`).

pub(crate) mod level;
pub(crate) mod mesh;
pub(crate) mod skeleton;
pub(crate) mod visual;
