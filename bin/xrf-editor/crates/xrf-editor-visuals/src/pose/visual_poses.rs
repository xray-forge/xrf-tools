use xrf_editor_core::session::Sessions;

use crate::pose::PosedVisualMotion;

/// Motions that viewers pose their models by, each under its own session.
pub type VisualPoses = Sessions<PosedVisualMotion>;
