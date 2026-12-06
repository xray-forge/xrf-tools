use xrf_editor_core::session::Sessions;

use crate::model::SelectedVisual;

/// The models open, each held by the tool that opened it.
pub type VisualModels = Sessions<SelectedVisual>;
